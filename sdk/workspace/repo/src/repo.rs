use std::{
    env, fs,
    path::{Path, PathBuf},
    sync::Arc,
};

use anyhow::{Context as _, Result, ensure};
use architect::Architect;
use graph::Graph;
use host::{Findings, Programs, Project, Runner, engine};
use model::Model;
use spec::{Located, Lock, Spec, Spoken};
use view::View;

use crate::{
    cache::{Cache, is_remote},
    draft::Draft,
    files::Files,
    folder::Folder,
    kept::Kept,
    modules::Modules,
};

/// A repository and what is wrong in it.
pub struct Checked {
    /// What was checked.
    pub project: Arc<Project>,
    /// What was found.
    pub findings: Findings,
}

impl Checked {
    /// What there is to see.
    #[must_use]
    pub fn view(&self) -> View {
        View::new(&self.project.graph, &self.project.spec.layers, &self.findings)
    }
}

/// A repository: where it is, what is kept beside its code, and what its spec has loaded.
pub struct Repo {
    /// Where it is.
    pub folder: Folder,
    /// Its spec, what that is locked to, and what was last seen.
    pub kept: Kept,
    modules: Modules,
}

impl Repo {
    /// The one `directory` is in: the nearest above it that has an `arch.spec`. Downloads
    /// are kept in `cache`.
    ///
    /// # Errors
    ///
    /// When there is none.
    pub fn open(directory: &Path, cache: &Path) -> Result<Self> {
        let none = || format!("no {} in {} or above", Spec::FILE, directory.display());
        Self::find(directory, cache)?.with_context(none)
    }

    /// The same, or nothing.
    ///
    /// # Errors
    ///
    /// When its spec cannot be read.
    pub fn find(directory: &Path, cache: &Path) -> Result<Option<Self>> {
        let directory =
            directory.canonicalize().with_context(|| directory.display().to_string())?;
        let root = directory.ancestors().find(|above| above.join(Spec::FILE).is_file());
        let Some(root) = root.map(Path::to_owned) else { return Ok(None) };
        let text = fs::read_to_string(root.join(Spec::FILE)).context(Spec::FILE)?;
        let kept = Kept { root: root.clone(), text };
        let modules = Modules { root: root.clone(), cache: Cache(cache.to_owned()) };
        Ok(Some(Self { folder: Folder { root, directory }, kept, modules }))
    }

    /// Its spec, to be changed.
    pub const fn draft(&mut self) -> Draft<'_> {
        Draft { kept: &mut self.kept, modules: &self.modules }
    }

    /// What it would be locked to now: the spec as it is, each URL as `known` has it, and only the
    /// others as they answer.
    ///
    /// # Errors
    ///
    /// When the spec does not read, or a URL does not answer.
    pub fn current(&self, known: &Lock) -> Result<Lock> {
        self.kept.current(&self.modules.cache, known)
    }

    /// Its spec and the graph of its code, with the languages as they are in `lock`.
    ///
    /// # Errors
    ///
    /// When the spec does not read, or a language is not what is locked.
    pub fn project(&self, lock: &Lock) -> Result<Project> {
        let spec = self.kept.spec()?;
        let Files { all, untracked } = Files::of(&self.folder.root)?;
        let graph = Arc::new(self.modules.graph(&spec, lock, all)?);
        Ok(Project { root: self.folder.root.clone(), spec, graph, untracked })
    }

    /// The graph of its code, with the languages as they are in `lock`.
    ///
    /// # Errors
    ///
    /// When a language does not load, or is not what is locked.
    pub fn graph(&self, lock: &Lock) -> Result<Graph> {
        self.modules.graph(&self.kept.spec()?, lock, Files::of(&self.folder.root)?.all)
    }

    /// Runs every check, with the modules as they are in `lock`; those of rules that run
    /// `programs` too, or not. Nothing is known yet: see [`Self::seen`].
    ///
    /// # Errors
    ///
    /// When the spec does not work, or a module is not what is locked.
    pub fn check(&self, lock: &Lock, programs: Programs) -> Result<Checked> {
        let project = Arc::new(self.project(lock)?);
        let mut runner = Runner::new(engine()?, programs);
        for rule in &project.spec.rules {
            runner.load(rule, &self.modules.module(&rule.module, lock)?)?;
        }
        let findings = runner.check(&project)?;
        Ok(Checked { project, findings })
    }

    /// Runs every check as it is locked, and sets aside what was known to be wrong.
    ///
    /// # Errors
    ///
    /// When it is not locked, or a check or `arch.view` does not work.
    pub fn judge(&self, programs: Programs) -> Result<Checked> {
        let mut checked = self.check(&self.kept.locked()?, programs)?;
        if let Some(seen) = self.kept.seen()? {
            let now = checked.view();
            seen.know(&now, &mut checked.findings);
        }
        Ok(checked)
    }

    /// `path`, from the root, as layers would see a file there.
    ///
    /// # Errors
    ///
    /// When a language does not read.
    pub fn located<'a>(&self, spec: &Spec, path: &'a str) -> Result<Located<'a>> {
        let lock = self.kept.last()?;
        for Spoken { path: language, .. } in &spec.languages {
            let language = self.modules.manifest(language, &lock)?;
            if language.reads(path) {
                return Ok(Located { path, joined: language.joins() });
            }
        }
        Ok(Located { path, joined: false })
    }

    /// The architects its spec names: files of its own, with their skills in `skills` beside the
    /// directory they are in.
    ///
    /// # Errors
    ///
    /// When one is not here, or is none.
    pub fn architects(&self) -> Result<Vec<Architect>> {
        let read = |Spoken { path, .. }: &Spoken| {
            ensure!(
                !is_remote(path),
                "{path}: an architect of your own is a file of the repository"
            );
            let directory = self.folder.root.join(path);
            let skills = directory.parent().and_then(Path::parent).context("it is in none")?;
            let skill = |name: &str| {
                let path = skills.join("skills").join(format!("{name}.md"));
                fs::read_to_string(&path).with_context(|| path.display().to_string())
            };
            let text = fs::read_to_string(&directory).with_context(|| path.clone())?;
            Architect::parse(&text, skill).with_context(|| path.clone())
        };
        self.kept.spec()?.architects.iter().map(read).collect()
    }

    /// The model its spec has it searched with, when it has one.
    ///
    /// # Errors
    ///
    /// When it is not locked, or not to be had.
    pub fn model(&self, lock: &Lock) -> Result<Option<Model>> {
        let Some(Spoken { path, .. }) = self.kept.spec()?.model else { return Ok(None) };
        let definition = self.modules.described(&path, lock)?;
        Model::new(&definition, |part| self.modules.cache.get(&part.url, &part.sha256)).map(Some)
    }

    /// What the rule or language that its spec calls `name` says of itself; nothing when it has
    /// none.
    ///
    /// # Errors
    ///
    /// When that cannot be read.
    pub fn about(&self, name: &str) -> Result<Option<String>> {
        let (spec, lock) = (self.kept.spec()?, self.kept.last()?);
        if let Some(rule) = spec.rules.iter().find(|rule| rule.name == name) {
            let wasm = self.modules.module(&rule.module, &lock)?;
            return host::about(&engine()?, &wasm).map(Some);
        }
        for language in &spec.languages {
            let definition = self.modules.manifest(&language.path, &lock)?;
            if definition.name == name {
                return Ok(Some(definition.about()));
            }
        }
        if let Some(model) = &spec.model {
            let definition = self.modules.described(&model.path, &lock)?;
            if definition.name == name {
                return Ok(Some(definition.about()));
            }
        }
        Ok(None)
    }
}

/// Where this person's downloads are kept.
///
/// # Errors
///
/// When neither `XDG_CACHE_HOME` nor `HOME` says where.
pub fn cache() -> Result<PathBuf> {
    let home = || Some(PathBuf::from(env::var_os("HOME")?).join(".cache"));
    // One that is empty or relative is none: https://specifications.freedesktop.org/basedir-spec
    let cache = env::var_os("XDG_CACHE_HOME").map(PathBuf::from);
    let cache = cache.filter(|cache| cache.is_absolute()).or_else(home);
    Ok(cache.context("neither XDG_CACHE_HOME nor HOME is set")?.join("opentyped/linter"))
}
