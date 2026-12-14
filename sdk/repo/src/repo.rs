use std::{
    env, fs,
    path::{Path, PathBuf},
    sync::Arc,
};

use anyhow::{Context as _, Result, ensure};
use fetch::Cache;
use graph::{Definition, Graph, Language, Paths};
use host::{Findings, Project, Runner};
use spec::{Lock, Spec};
use view::View;

use crate::files::{Files, files};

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

/// A directory with an `arch.spec`.
pub struct Repo {
    root: PathBuf,
    /// The spec's text, as it is locked.
    text: String,
    cache: Cache,
}

impl Repo {
    /// The one `directory` is in: the nearest above it that has an `arch.spec`. Downloads
    /// are kept in `cache`.
    ///
    /// # Errors
    ///
    /// When there is none.
    pub fn open(directory: &Path, cache: &Path) -> Result<Self> {
        let directory =
            directory.canonicalize().with_context(|| directory.display().to_string())?;
        let root = directory.ancestors().find(|above| above.join(Spec::FILE).is_file());
        let root =
            root.with_context(|| format!("no {} in {} or above", Spec::FILE, directory.display()))?;
        let text = fs::read_to_string(root.join(Spec::FILE))?;
        Ok(Self { root: root.to_owned(), text, cache: Cache::new(cache) })
    }

    /// Runs every check, with the modules as they are in `lock`. Nothing is known yet: see
    /// [`Self::seen`].
    ///
    /// # Errors
    ///
    /// When the spec does not work, or a module is not what is locked.
    pub fn check(&self, lock: &Lock) -> Result<Checked> {
        let project = Arc::new(self.project(lock)?);
        let mut runner = Runner::new(engine()?);
        for rule in &project.spec.rules {
            runner.load(rule, &self.module(&rule.module, lock)?)?;
        }
        let findings = runner.check(&project)?;
        Ok(Checked { project, findings })
    }

    /// Its spec and the graph of its code, with the languages as they are in `lock`.
    ///
    /// # Errors
    ///
    /// When the spec does not read, or a language is not what is locked.
    pub fn project(&self, lock: &Lock) -> Result<Project> {
        let spec = Spec::parse(&self.text)?;
        let Files { all, untracked } = files(&self.root)?;
        let graph = Arc::new(self.read(&spec, lock, all)?);
        Ok(Project { root: self.root.clone(), spec, graph, untracked })
    }

    /// What was last seen of it, when that is kept.
    ///
    /// # Errors
    ///
    /// When `arch.view` is there, but does not read.
    pub fn seen(&self) -> Result<Option<View>> {
        let text = fs::read_to_string(self.root.join(View::FILE)).ok();
        text.as_deref().map(View::parse).transpose()
    }

    /// Keeps `view` as what was last seen.
    ///
    /// # Errors
    ///
    /// When `arch.view` cannot be written.
    pub fn see(&self, view: &View) -> Result<()> {
        fs::write(self.root.join(View::FILE), view.text()).with_context(|| View::FILE.to_owned())
    }

    /// The graph of its code, with the languages as they are in `lock`.
    ///
    /// # Errors
    ///
    /// When a language does not load, or is not what is locked.
    pub fn graph(&self, lock: &Lock) -> Result<Graph> {
        self.read(&Spec::parse(&self.text)?, lock, files(&self.root)?.all)
    }

    /// What it would be locked to now: the spec as it is, and what every URL answers.
    ///
    /// # Errors
    ///
    /// When the spec does not read, or a URL does not answer.
    pub fn current(&self) -> Result<Lock> {
        let spec = Spec::parse(&self.text)?;
        let mut lock = Lock { spec: fetch::digest(self.text.as_bytes()), ..Lock::default() };
        for module in spec.modules() {
            self.pin(module, &mut lock)?;
        }
        for language in &spec.languages {
            for grammar in self.manifest(language, &lock)?.grammars {
                self.pin(&grammar.module, &mut lock)?;
            }
        }
        Ok(lock)
    }

    fn pin(&self, module: &str, lock: &mut Lock) -> Result<()> {
        if fetch::is_remote(module) {
            lock.modules.insert(module.to_owned(), self.cache.download(module)?.sha256);
        }
        Ok(())
    }

    /// What it is locked to.
    ///
    /// # Errors
    ///
    /// When it is not, or the spec changed since.
    pub fn locked(&self) -> Result<Lock> {
        let text = fs::read_to_string(self.root.join(Lock::FILE));
        let lock = Lock::parse(&text.context("there is no arch.lock: run `linter lock`")?)?;
        let same = lock.spec == fetch::digest(self.text.as_bytes());
        ensure!(same, "arch.spec changed since it was locked: run `linter lock` if it is meant");
        Ok(lock)
    }

    /// Locks it to `lock`.
    ///
    /// # Errors
    ///
    /// When `arch.lock` cannot be written.
    pub fn lock(&self, lock: &Lock) -> Result<()> {
        fs::write(self.root.join(Lock::FILE), lock.text()?).with_context(|| Lock::FILE.to_owned())
    }

    fn read(&self, spec: &Spec, lock: &Lock, all: Vec<String>) -> Result<Graph> {
        let engine = engine()?;
        let load = |language: &String| {
            let manifest = self.manifest(language, lock)?;
            Language::new(&engine, manifest, |grammar| self.module(grammar, lock))
        };
        let languages = spec.languages.iter().map(load).collect::<Result<Vec<_>>>()?;
        let one_of = |paths: &[spec::Paths], path: &str| paths.iter().any(|one| one.has(path));
        let ignore = |path: &str| one_of(&spec.ignore, path);
        let tests = |path: &str| one_of(&spec.tests, path);
        let paths = Paths { all, ignore: &ignore, tests: &tests };
        graph::scan(&engine, &self.root, &languages, paths)
    }

    fn manifest(&self, language: &str, lock: &Lock) -> Result<Definition> {
        let text = String::from_utf8(self.module(language, lock)?)?;
        Definition::parse(&text).with_context(|| language.to_owned())
    }

    /// The bytes of `module`: a path from the root, or a URL as locked.
    fn module(&self, module: &str, lock: &Lock) -> Result<Vec<u8>> {
        if !fetch::is_remote(module) {
            return fs::read(self.root.join(module)).with_context(|| format!("reading {module}"));
        }
        let sha256 = lock.modules.get(module);
        self.cache.get(module, sha256.with_context(|| format!("{module} is not locked"))?)
    }
}

/// Where this person's downloads are kept.
///
/// # Errors
///
/// When neither `XDG_CACHE_HOME` nor `HOME` says where.
pub fn cache() -> Result<PathBuf> {
    let home = || Some(PathBuf::from(env::var_os("HOME")?).join(".cache"));
    let cache = env::var_os("XDG_CACHE_HOME").map(PathBuf::from).or_else(home);
    Ok(cache.context("neither XDG_CACHE_HOME nor HOME is set")?.join("opentyped/linter"))
}

/// An engine that keeps what it compiled, in wasmtime's own cache.
fn engine() -> Result<wasmtime::Engine> {
    let engine = || {
        let mut config = wasmtime::Config::new();
        config.cache(Some(wasmtime::Cache::new(wasmtime::CacheConfig::new())?));
        wasmtime::Engine::new(&config)
    };
    engine().map_err(|error| anyhow::anyhow!("starting wasmtime: {error:#}"))
}
