use anyhow::{Context as _, Result, bail, ensure};
use graph::Graph;
use model::Model;
use source::{Code, Installed, Languages, Modules, Paths, engine};
use spec::{Located, Spec, Spoken};

/// How many directories are told: a vendored dependency may be one each.
const TOLD: usize = 10;

/// What a spec names that is loaded: rules, languages with their grammars and packs, a model.
pub struct Equipment {
    pub(crate) spec: Spec,
    pub(crate) modules: Modules,
}

impl Equipment {
    /// The graph of `all` its files, in the languages the spec names.
    pub(crate) fn read(&self, all: Vec<String>) -> Result<Graph> {
        let Self { spec, modules } = self;
        let one_of = |paths: &[spec::Paths], path: &str| paths.iter().any(|one| one.has(path));
        let ignore = |path: &str| one_of(&spec.ignore, path);
        let tests = |path: &str| one_of(&spec.tests, path);
        if let Some(inner) = all.iter().find(|path| path.ends_with('/') && !ignore(path)) {
            bail!(
                "{inner} is a Git repository of its own, so nothing was checked: have .gitignore \
                 leave it out, make it a submodule, or ignore it in arch.spec with a reason"
            );
        }
        let definition = |one: &Spoken| Ok((one.path.clone(), modules.definition(&one.path)?));
        let definitions = spec.languages.iter().map(definition).collect::<Result<_>>()?;
        let languages = Languages::load(modules, definitions).context("arch.spec")?;
        let read: Vec<String> = all.iter().filter(|path| !ignore(path)).cloned().collect();
        refuse(&Installed::among(&modules.root, &read, &languages.all))?;
        let paths = Paths { all, ignore: &ignore, tests: &tests };
        Ok(Code::read(&modules.root, &languages, paths)?.into())
    }

    /// `path`, from the root, as layers would see a file there.
    ///
    /// # Errors
    ///
    /// When a language does not read.
    pub fn located<'a>(&self, path: &'a str) -> Result<Located<'a>> {
        for Spoken { path: language, .. } in &self.spec.languages {
            let language = self.modules.definition(language)?;
            if language.reads(path) {
                return Ok(Located { path, joined: language.joins() });
            }
        }
        Ok(Located { path, joined: false })
    }

    /// The model the spec has code searched with, when it has one.
    ///
    /// # Errors
    ///
    /// When it is not locked, or not to be had.
    pub fn model(&self) -> Result<Option<Model>> {
        let Some(Spoken { path, .. }) = &self.spec.model else { return Ok(None) };
        let definition = self.described(path)?;
        Model::new(&definition, |part| self.modules.cache.get(&part.url, &part.sha256)).map(Some)
    }

    /// What the rule or language the spec calls `name` says of itself; nothing when it has
    /// none.
    ///
    /// # Errors
    ///
    /// When that cannot be read.
    pub fn about(&self, name: &str) -> Result<Option<String>> {
        let Self { spec, modules } = self;
        if let Some(rule) = spec.rules.iter().find(|rule| rule.name == name) {
            let wasm = modules.module(&rule.module)?;
            return host::about(&engine()?, &wasm).map(Some);
        }
        for language in &spec.languages {
            let definition = modules.definition(&language.path)?;
            if definition.name == name {
                return Ok(Some(definition.about()));
            }
        }
        if let Some(model) = &spec.model {
            let definition = self.described(&model.path)?;
            if definition.name == name {
                return Ok(Some(definition.about()));
            }
        }
        Ok(None)
    }

    /// The model whose file `path` is.
    fn described(&self, path: &str) -> Result<model::Definition> {
        let text = String::from_utf8(self.modules.module(path)?)?;
        model::Definition::parse(&text).with_context(|| path.to_owned())
    }
}

/// Refuses a repository that has `found` among its files: reading it would take the time of all of it.
fn refuse(found: &[Installed]) -> Result<()> {
    let more = found.len().saturating_sub(TOLD);
    let more = if more > 0 { format!("\n  and {more} more") } else { String::new() };
    let tell = |one: &Installed| format!("  {}: {} files", one.directory, one.count);
    ensure!(
        found.is_empty(),
        "this is installed or built, not written here, so nothing was checked:\n{}{more}\n\
         have .gitignore leave it out, or where it is committed, arch.spec: \
         ignore \"<directory>/**\" reason=\"<why>\"",
        found.iter().take(TOLD).map(tell).collect::<Vec<_>>().join("\n")
    );
    Ok(())
}
