use std::{collections::HashMap, sync::Arc};

use anyhow::{Context as _, Result, anyhow};
use spec::{Check, Rule, overlap, place};
use wasmtime::{
    Engine, Store,
    component::{Component, HasSelf, Linker, ResourceTable},
};
use wasmtime_wasi::{FsPerms, WasiCtxBuilder, p2::add_to_linker_sync};

use crate::{
    bindings::{Request, Rule as Module, RulePre},
    finding::Findings,
    project::Project,
    state::State,
};

/// Every rule of a spec, loaded.
pub struct Runner {
    engine: Engine,
    rules: HashMap<String, Loaded>,
}

struct Loaded {
    module: RulePre<State>,
    run: Vec<String>,
}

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
        for paths in &spec.ignore {
            findings.idle(paths, &graph.ignored.iter().map(String::as_str));
        }
        for paths in &spec.tests {
            findings.idle(paths, &graph.files.iter().map(|file| file.path.as_str()));
        }
        for file in &graph.files {
            if let Some(both) = overlap(&spec.layers, &file.path) {
                findings.unsure(&file.path, both);
            }
        }
        for check in &project.spec.checks {
            let request = request(project, check)?;
            if request.files.is_empty() {
                let layer = check.layers.last().map_or("the project", String::as_str);
                let message = format!("nothing is in `{layer}`: this checks nothing");
                findings.about_spec(check.line, &message, "fix the layer's path, or remove it");
                continue;
            }
            let found = self.run(project, check, &request);
            let name = &check.config.name;
            let found = found.with_context(|| format!("arch.spec:{}: {name}", check.line))?;
            findings.add(check, found);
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

    fn run(
        &self,
        project: &Arc<Project>,
        check: &Check,
        request: &Request,
    ) -> Result<Vec<crate::bindings::Finding>> {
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
            };
            let mut store = Store::new(&self.engine, state);
            let module = rule.module.instantiate(&mut store)?;
            module.call_check(&mut store, request)
        };
        call().map_err(|error| anyhow!("{error:#}"))?.map_err(|error| anyhow!(error))
    }
}

/// What `check` applies to: the files of its layer, or all.
fn request(project: &Project, check: &Check) -> Result<Request> {
    let mut request = Request {
        config: serde_json::to_string(&check.config)?,
        layers: check.layers.clone(),
        beside: spec::beside(&project.spec.layers, &check.layers),
        instances: Vec::new(),
        files: Vec::new(),
        sources: Vec::new(),
        untracked: Vec::new(),
    };
    for file in &project.graph.files {
        let places = place(&project.spec.layers, &file.path);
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
