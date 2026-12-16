use std::{
    env, fs,
    io::ErrorKind,
    path::{Component, Path, PathBuf},
    sync::Arc,
};

use anyhow::{Context as _, Result, bail, ensure};
use architect::Architect;
use graph::{Ecosystem, Graph, Paths};
use host::{Findings, Programs, Project, Runner, engine};
use lang::{Definition, Language, Packaging, Parser, Span};
use model::Model;
use packager::Packager;
use spec::{Located, Lock, Spec, Spoken};
use view::View;

use crate::{
    cache::{Cache, digest, is_remote},
    files::Files,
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

/// A directory with an `arch.spec`.
// linter:allow each -- 31 methods, to be taken apart: the spec, the lock, the cache, the checks
pub struct Repo {
    root: PathBuf,
    /// Where it was opened from: in there, or below.
    directory: PathBuf,
    /// The spec's text, as it is locked.
    pub(crate) text: String,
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
        Ok(Some(Self { root, text, cache: Cache(cache.to_owned()), directory }))
    }

    /// The path from the root of what is at `path`, as written where this was opened from.
    ///
    /// # Errors
    ///
    /// When that is not in the repository.
    pub fn path(&self, path: &str) -> Result<String> {
        let mut full = PathBuf::new();
        for part in self.directory.join(path).components() {
            match part {
                Component::ParentDir => drop(full.pop()),
                Component::CurDir => {}
                _ => full.push(part),
            }
        }
        let inside = full.strip_prefix(&self.root);
        let inside = inside.with_context(|| format!("{path} is not in {}", self.root.display()))?;
        Ok(inside.to_str().with_context(|| format!("{path} is not UTF-8"))?.to_owned())
    }

    /// `path`, from the root, as layers would see a file there.
    ///
    /// # Errors
    ///
    /// When a language does not read.
    pub fn located<'a>(&self, spec: &Spec, path: &'a str) -> Result<Located<'a>> {
        let lock = self.last()?;
        for Spoken { path: language, .. } in &spec.languages {
            let language = self.manifest(language, &lock)?;
            if language.reads(path) {
                return Ok(Located { path, joined: language.joins() });
            }
        }
        Ok(Located { path, joined: false })
    }

    /// The same, of something that is there.
    ///
    /// # Errors
    ///
    /// When it is not.
    pub fn existing(&self, path: &str) -> Result<String> {
        let inside = self.path(path)?;
        ensure!(self.root.join(&inside).exists(), "there is no {path}");
        Ok(inside)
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
            runner.load(rule, &self.module(&rule.module, lock)?)?;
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
        let mut checked = self.check(&self.locked()?, programs)?;
        if let Some(seen) = self.seen()? {
            let now = checked.view();
            seen.know(&now, &mut checked.findings);
        }
        Ok(checked)
    }

    /// Its spec.
    ///
    /// # Errors
    ///
    /// When it does not read.
    pub fn spec(&self) -> Result<Spec> {
        Spec::parse(&self.text)
    }

    /// Its spec and the graph of its code, with the languages as they are in `lock`.
    ///
    /// # Errors
    ///
    /// When the spec does not read, or a language is not what is locked.
    pub fn project(&self, lock: &Lock) -> Result<Project> {
        let spec = self.spec()?;
        let Files { all, untracked } = Files::of(&self.root)?;
        let graph = Arc::new(self.read(&spec, lock, all)?);
        Ok(Project { root: self.root.clone(), spec, graph, untracked })
    }

    /// What was last seen of it, when that is kept.
    ///
    /// # Errors
    ///
    /// When `arch.view` is there, but does not read.
    pub fn seen(&self) -> Result<Option<View>> {
        self.kept(View::FILE)?.as_deref().map(View::parse).transpose()
    }

    /// Keeps `view` as what was last seen.
    ///
    /// # Errors
    ///
    /// When `arch.view` cannot be written.
    pub fn see(&self, view: &View) -> Result<()> {
        self.write(View::FILE, &view.text())
    }

    /// The graph of its code, with the languages as they are in `lock`.
    ///
    /// # Errors
    ///
    /// When a language does not load, or is not what is locked.
    pub fn graph(&self, lock: &Lock) -> Result<Graph> {
        self.read(&self.spec()?, lock, Files::of(&self.root)?.all)
    }

    /// What it would be locked to now: the spec as it is, each URL as `known` has it, and
    /// only the others as they answer.
    ///
    /// # Errors
    ///
    /// When the spec does not read, or a URL does not answer.
    pub fn current(&self, known: &Lock) -> Result<Lock> {
        let spec = self.spec()?;
        let mut lock = Lock { spec: digest(self.text.as_bytes()), ..Lock::default() };
        for module in spec.modules().filter(|module| is_remote(module)) {
            let sha256 = match known.modules.get(module) {
                Some(sha256) => sha256.clone(),
                None => self.cache.download(module)?,
            };
            lock.modules.insert(module.to_owned(), sha256);
        }
        Ok(lock)
    }

    /// What it was last locked to, whatever its spec was then; nothing when it never was.
    ///
    /// # Errors
    ///
    /// When `arch.lock` is there, but does not read.
    pub fn last(&self) -> Result<Lock> {
        let text = self.kept(Lock::FILE)?;
        Ok(text.as_deref().map(Lock::parse).transpose()?.unwrap_or_default())
    }

    /// What is on the lines of `span` in the file at `path`.
    ///
    /// # Errors
    ///
    /// When that cannot be read.
    pub fn code(&self, path: &str, span: Span) -> Result<String> {
        let text = fs::read(self.root.join(path)).with_context(|| path.to_owned())?;
        let text = String::from_utf8_lossy(&text);
        let before = span.first.saturating_sub(1) as usize;
        let lines = text.lines().skip(before).take(span.last as usize - before);
        Ok(lines.collect::<Vec<_>>().join("\n"))
    }

    /// Writes `text` as its file called `name`.
    pub(crate) fn write(&self, name: &str, text: &str) -> Result<()> {
        fs::write(self.root.join(name), text).with_context(|| name.to_owned())
    }

    /// The text of its file called `name`; nothing when there is none.
    fn kept(&self, name: &str) -> Result<Option<String>> {
        match fs::read_to_string(self.root.join(name)) {
            Ok(text) => Ok(Some(text)),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error).with_context(|| name.to_owned()),
        }
    }

    /// What it is locked to.
    ///
    /// # Errors
    ///
    /// When it is not, or the spec changed since.
    pub fn locked(&self) -> Result<Lock> {
        let text = fs::read_to_string(self.root.join(Lock::FILE));
        let lock = Lock::parse(&text.context("there is no arch.lock: run `linter lock`")?)?;
        let same = lock.spec == digest(self.text.as_bytes());
        ensure!(same, "arch.spec changed since it was locked: run `linter lock` if it is meant");
        Ok(lock)
    }

    /// Locks it to `lock`.
    ///
    /// # Errors
    ///
    /// When `arch.lock` cannot be written.
    pub fn lock(&self, lock: &Lock) -> Result<()> {
        self.write(Lock::FILE, &lock.text()?)
    }

    fn read(&self, spec: &Spec, lock: &Lock, all: Vec<String>) -> Result<Graph> {
        let engine = engine()?;
        let (mut languages, mut ecosystems) = (Vec::<Arc<Language>>::new(), Vec::new());
        for Spoken { path, .. } in &spec.languages {
            let definition = self.manifest(path, lock)?;
            let name = &definition.name;
            let twice = languages.iter().any(|known| known.name() == name);
            ensure!(!twice, "arch.spec has `{name}` twice: {path} is another file of it");
            let grammar = |module: &str, sha: &str| self.beside(path, module, Some(sha));
            let language = Language::new(&engine, definition, grammar)?;
            if let Some(Packaging { module, sha256, .. }) = language.packaging() {
                let wasm = self.beside(path, module, sha256.as_deref())?;
                let packager = Packager::load(&engine, &wasm).with_context(|| module.clone())?;
                let language = Arc::clone(&language);
                ecosystems.push(Ecosystem { language, packager: Arc::new(packager) });
            }
            languages.push(language);
        }
        let one_of = |paths: &[spec::Paths], path: &str| paths.iter().any(|one| one.has(path));
        let ignore = |path: &str| one_of(&spec.ignore, path);
        let tests = |path: &str| one_of(&spec.tests, path);
        if let Some(inner) = all.iter().find(|path| path.ends_with('/') && !ignore(path)) {
            bail!(
                "{inner} is a Git repository of its own, so nothing was checked: have .gitignore \
                 leave it out, make it a submodule, or ignore it in arch.spec with a reason"
            );
        }
        let paths = Paths { all, ignore: &ignore, tests: &tests };
        graph::scan(&|| Parser::new(&engine), &self.root, &languages, &ecosystems, paths)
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
            let directory = self.root.join(path);
            let skills = directory.parent().and_then(Path::parent).context("it is in none")?;
            let skill = |name: &str| {
                let path = skills.join("skills").join(format!("{name}.md"));
                fs::read_to_string(&path).with_context(|| path.display().to_string())
            };
            let text = fs::read_to_string(&directory).with_context(|| path.clone())?;
            Architect::parse(&text, skill).with_context(|| path.clone())
        };
        self.spec()?.architects.iter().map(read).collect()
    }

    /// The model its spec has it searched with, when it has one.
    ///
    /// # Errors
    ///
    /// When it is not locked, or not to be had.
    pub fn model(&self, lock: &Lock) -> Result<Option<Model>> {
        let Some(Spoken { path, .. }) = self.spec()?.model else { return Ok(None) };
        let definition = self.described(&path, lock)?;
        Model::new(&definition, |part| self.cache.get(&part.url, &part.sha256)).map(Some)
    }

    pub(crate) fn described(&self, model: &str, lock: &Lock) -> Result<model::Definition> {
        let text = String::from_utf8(self.module(model, lock)?)?;
        model::Definition::parse(&text).with_context(|| model.to_owned())
    }

    pub(crate) fn manifest(&self, language: &str, lock: &Lock) -> Result<Definition> {
        let text = String::from_utf8(self.module(language, lock)?)?;
        Definition::parse(&text).with_context(|| language.to_owned())
    }

    /// The bytes of `module`, which `language` names by its URL or its path from there. It has to
    /// be `sha256`, which only what is here can do without.
    fn beside(&self, language: &str, module: &str, sha256: Option<&str>) -> Result<Vec<u8>> {
        let beside = language.rsplit_once('/').map_or("", |(directory, _)| directory);
        let full = match beside {
            _ if is_remote(module) => module.to_owned(),
            "" => module.to_owned(),
            _ => format!("{beside}/{module}"),
        };
        if is_remote(&full) {
            let sha256 =
                sha256.with_context(|| format!("{language} gives no sha256 of {module}"))?;
            return self.cache.get(&full, sha256);
        }
        let bytes = fs::read(self.root.join(&full)).with_context(|| format!("reading {full}"))?;
        let found = digest(&bytes);
        let is = sha256.is_none_or(|sha256| sha256 == found);
        ensure!(is, "{full} is not {}, but {found}", sha256.unwrap_or_default());
        Ok(bytes)
    }

    /// The bytes of `module`: a path from the root, or a URL as locked.
    pub(crate) fn module(&self, module: &str, lock: &Lock) -> Result<Vec<u8>> {
        if !is_remote(module) {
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
    // One that is empty or relative is none: https://specifications.freedesktop.org/basedir-spec
    let cache = env::var_os("XDG_CACHE_HOME").map(PathBuf::from);
    let cache = cache.filter(|cache| cache.is_absolute()).or_else(home);
    Ok(cache.context("neither XDG_CACHE_HOME nor HOME is set")?.join("opentyped/linter"))
}
