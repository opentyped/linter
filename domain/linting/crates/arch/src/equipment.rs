use anyhow::{Context as _, Result, bail, ensure};
use graph::Graph;
use source::{Code, Installed, Languages, Modules, Paths, engine};
use spec::{File, Language, Name, Path, Spec};

/// How many directories are told: a vendored dependency may be one each.
const TOLD: usize = 10;

/// What a spec names that is loaded: rules, languages with their grammars and packs.
pub struct Equipment {
    pub(crate) spec: Spec,
    pub(crate) modules: Modules,
}

impl Equipment {
    /// The graph of `all` its files, in the languages the spec names.
    pub(crate) fn read(&self, all: Vec<String>) -> Result<Graph> {
        let Self { spec, modules } = self;
        let ignore =
            |path: &str| spec.ignores().iter().any(|one| one.patterns().holds(&Path::from(path)));
        let tests =
            |path: &str| spec.tests().iter().any(|one| one.patterns().holds(&Path::from(path)));
        if let Some(inner) = all.iter().find(|path| path.ends_with('/') && !ignore(path)) {
            bail!(
                "{inner} is a Git repository of its own, so nothing was checked: have .gitignore \
                 leave it out, make it a submodule, or ignore it in arch.spec with a reason"
            );
        }
        let definition = |one: &Language| {
            let location = one.location().as_str();
            Ok((location.to_owned(), modules.definition(location)?))
        };
        let definitions = spec.languages().iter().map(definition).collect::<Result<_>>()?;
        let languages = Languages::load(modules, definitions).context("arch.spec")?;
        let read: Vec<String> = all.iter().filter(|path| !ignore(path)).cloned().collect();
        refuse(&Installed::among(&modules.root, &read, &languages.all))?;
        let paths = Paths { all, ignore: &ignore, tests: &tests };
        Ok(Code::read(&modules.root, &languages, paths)?.into())
    }

    /// The file at `path`, from the root, as layers would see it.
    ///
    /// # Errors
    ///
    /// When a language does not read.
    pub fn file(&self, path: &str) -> Result<File> {
        for language in self.spec.languages() {
            let language = self.modules.definition(language.location().as_str())?;
            if language.reads(path) && language.joins() {
                return Ok(File::Stem(Path::from(path)));
            }
            if language.reads(path) {
                return Ok(File::Plain(Path::from(path)));
            }
        }
        Ok(File::Plain(Path::from(path)))
    }

    /// What the rule or language the spec calls `name` says of itself; nothing when it has
    /// none.
    ///
    /// # Errors
    ///
    /// When that cannot be read.
    pub fn about(&self, name: &str) -> Result<Option<String>> {
        let Self { spec, modules } = self;
        if let Some(rule) = spec.rules().get(&Name::from(name)) {
            let wasm = modules.module(rule.location().as_str())?;
            return host::describe(&engine()?, &wasm).map(Some);
        }
        for language in spec.languages() {
            let definition = modules.definition(language.location().as_str())?;
            if definition.name == name {
                return Ok(Some(definition.about()));
            }
        }
        Ok(None)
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
