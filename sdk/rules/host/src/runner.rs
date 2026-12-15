use std::{collections::HashMap, sync::Arc};

use anyhow::{Context as _, Error, Result, anyhow};
use spec::{Check, Rule, inside, overlap, place};
use wasmtime::{
    Cache, CacheConfig, Config, Engine, Store,
    component::{Component, HasSelf, Linker, ResourceTable},
};
use wasmtime_wasi::{FsPerms, WasiCtxBuilder, p2::add_to_linker_sync};

use crate::{
    bindings::{Request, Rule as Module, RulePre},
    finding::Findings,
    located::located,
    project::Project,
    state::State,
};

/// An engine for rules and grammars, which keeps what it compiled in wasmtime's own cache.
///
/// # Errors
///
/// When there is no place for that cache.
pub fn engine() -> Result<Engine> {
    let engine = || {
        let mut config = Config::new();
        config.cache(Some(Cache::new(CacheConfig::new())?));
        Engine::new(&config)
    };
    engine().map_err(|error| anyhow!("starting wasmtime: {error:#}"))
}

/// What the rule that is `wasm` says of itself. It is given nothing of any repository.
///
/// # Errors
///
/// When it is not a rule.
pub fn about(engine: &Engine, wasm: &[u8]) -> Result<String> {
    let ask = || -> wasmtime::Result<String> {
        let component = Component::new(engine, wasm)?;
        let mut linker = Linker::new(engine);
        linker.define_unknown_imports_as_traps(&component)?;
        let mut store = Store::new(engine, ());
        Module::instantiate(&mut store, &component, &linker)?.call_about(&mut store)
    };
    ask().map_err(|error| anyhow!("{error:#}")).context("is not a rule")
}

/// Every rule of a spec, loaded.
pub struct Runner {
    engine: Engine,
    rules: HashMap<String, Loaded>,
}

struct Loaded {
    module: RulePre<State>,
    run: Vec<String>,
}

/// What a rule found, and the programs it ran.
type Ran = (Vec<crate::bindings::Finding>, Vec<String>);

impl Runner {
    /// A runner with no rule yet.
    #[must_use]
    pub fn new(engine: Engine) -> Self {
        Self { engine, rules: HashMap::new() }
    }

    /// Loads `rule` from `wasm`, its module.
    ///
    /// # Errors
    ///
    /// When it is not a rule: not a component, or not of this version's contract.
    pub fn load(&mut self, rule: &Rule, wasm: &[u8]) -> Result<()> {
        let load = || -> wasmtime::Result<RulePre<State>> {
            let component = Component::new(&self.engine, wasm)?;
            let mut linker = Linker::new(&self.engine);
            add_to_linker_sync(&mut linker)?;
            Module::add_to_linker::<_, HasSelf<_>>(&mut linker, |state| state)?;
            RulePre::new(linker.instantiate_pre(&component)?)
        };
        let module = load().map_err(|error| anyhow!("{error:#}"));
        let module = module.with_context(|| format!("loading rule `{}`", rule.name))?;
        self.rules.insert(rule.name.clone(), Loaded { module, run: rule.run.clone() });
        Ok(())
    }

    /// Runs every check of `project`'s spec.
    ///
    /// # Errors
    ///
    /// When a check is configured wrong, its rule is not loaded, or fails.
    pub fn check(&self, project: &Arc<Project>) -> Result<Findings> {
        let mut findings = Findings::default();
        for file in project.graph.files.iter().filter(|file| file.broken) {
            findings.unread(&file.path);
        }
        let (spec, graph) = (&project.spec, &project.graph);
        for file in &graph.files {
            if let Some(both) = overlap(&spec.layers, located(file)) {
                findings.unsure(&file.path, both);
            }
        }
        findings.unused(spec, graph);
        let mut ran: HashMap<&str, Vec<String>> = HashMap::new();
        let found = parallel::each(
            &spec.checks,
            || Ok::<_, Error>(()),
            |(), check| self.one(project, check),
        )?;
        for (check, found) in spec.checks.iter().zip(found) {
            let Some(found) = found else { continue };
            let (found, programs) = found?;
            ran.entry(&check.config.name).or_default().extend(programs);
            findings.add(check, found);
        }
        for rule in &spec.rules {
            // One that did not get to run at all is told of elsewhere.
            let Some(ran) = ran.get(rule.name.as_str()) else { continue };
            for program in rule.run.iter().filter(|program| !ran.contains(program)) {
                let message = format!("lets `{}` run `{program}`, which it does not", rule.name);
                findings.about_spec(rule.line, &message, "remove it");
            }
        }
        for file in &graph.files {
            findings.allow(file, &spec.rules);
            let excepts = spec.checks.iter().flat_map(|check| &check.except);
            for paths in excepts.filter(|paths| file.language.is_some() && paths.has(&file.path)) {
                let message = format!("excepts {}, which can say so itself", file.path);
                findings.about_spec(
                    paths.line,
                    &message,
                    "a comment there: linter:allow <rule> -- <why>",
                );
            }
        }
        Ok(findings.sorted())
    }

    /// What `check` finds, and what it ran; nothing when there is nothing for it to look at,
    /// which is said of its layer already. One that is wrong stops no other.
    fn one(&self, project: &Arc<Project>, check: &Check) -> Result<Option<Result<Ran>>> {
        let request = request(project, check)?;
        if request.files.is_empty() {
            return Ok(None);
        }
        let found = self.run(project, check, &request);
        Ok(Some(found.with_context(|| format!("arch.spec:{}: {}", check.line, check.config.name))))
    }

    fn run(&self, project: &Arc<Project>, check: &Check, request: &Request) -> Result<Ran> {
        let rule = self.rules.get(&check.config.name).context("not loaded")?;
        let mut wasi = WasiCtxBuilder::new();
        wasi.inherit_stderr();
        let mut call = || -> wasmtime::Result<_> {
            wasi.preopened_dir(&project.root, "/", FsPerms::ReadOnly)?;
            let state = State {
                wasi: wasi.build(),
                table: ResourceTable::new(),
                project: Arc::clone(project),
                run: rule.run.clone(),
                ran: Vec::new(),
            };
            let mut store = Store::new(&self.engine, state);
            let module = rule.module.instantiate(&mut store)?;
            let found = module.call_check(&mut store, request)?;
            Ok(found.map(|found| (found, store.into_data().ran)))
        };
        call().map_err(|error| anyhow!("{error:#}"))?.map_err(|error| anyhow!(error))
    }
}

/// What `check` applies to: the files of its layer, or all.
fn request(project: &Project, check: &Check) -> Result<Request> {
    let layers = &project.spec.layers;
    let mut request = Request {
        config: serde_json::to_string(&check.config)?,
        layers: check.layers.clone(),
        beside: inside(layers, check.layers.split_last().map_or(&[], |(_, outer)| outer)),
        within: inside(layers, &check.layers),
        instances: Vec::new(),
        files: Vec::new(),
        sources: Vec::new(),
        untracked: Vec::new(),
    };
    for file in &project.graph.files {
        let places = place(&project.spec.layers, located(file));
        let within = places.iter().map(|place| &place.layer).take(check.layers.len());
        if !within.eq(&check.layers) {
            continue;
        }
        let instance = check.layers.len().checked_sub(1).map(|at| places[at].instance.clone());
        let instance = instance.unwrap_or_default();
        if !request.instances.contains(&instance) {
            request.instances.push(instance);
        }
        request.files.push(file.path.clone());
        if project.untracked.binary_search(&file.path).is_ok() {
            request.untracked.push(file.path.clone());
        }
        if file.language.is_some() && !file.test {
            request.sources.push(file.path.clone());
        }
    }
    Ok(request)
}
