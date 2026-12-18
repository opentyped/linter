//! What the architects ask of what is outside them, and never make: the files of a repository, its spec, and
//! what its index knows.

use std::{path::PathBuf, sync::OnceLock};

use anyhow::Result;
use arch::{Accepted, Arch, Trust};
use source::{Cache, Files};
use store::{file, note};

use crate::{Name, Path, Rule, Subject};

/// The files of a repository.
pub(crate) struct Repository {
    root: PathBuf,
}

impl Repository {
    /// The one `directory` is in.
    ///
    /// # Errors
    ///
    /// When it is in none.
    pub(crate) fn of(directory: &std::path::Path) -> Result<Self> {
        Ok(Self { root: Files::root(directory)? })
    }

    /// Where it is.
    pub(crate) fn root(&self) -> &std::path::Path {
        &self.root
    }

    /// Whether something is at `path`.
    pub(crate) fn has(&self, path: &Path) -> bool {
        self.root.join(path).exists()
    }
}

/// The arch.spec in force: the architects it names, the rules it checks with, and what `check` finds.
pub(crate) struct Spec {
    arch: Arch,
    /// The files of the architects it names, from its root.
    architects: Vec<Path>,
    /// The rules it checks with.
    checks: Vec<Rule>,
    /// Those of its rules that run programs.
    running: Vec<Rule>,
    /// How many problems `check` finds, or why it cannot tell, once that was asked.
    problems: OnceLock<Result<usize, String>>,
}

impl Spec {
    /// The one found from `directory`, there or above it; none where there is none.
    ///
    /// # Errors
    ///
    /// When it does not read.
    pub(crate) fn find(directory: &std::path::Path, cache: &Cache) -> Result<Option<Self>> {
        let Some(arch) = Arch::find(directory, cache)? else { return Ok(None) };
        let spec = arch.kept.spec()?;
        let architects = spec.architects().iter().map(|it| Path::from(it.location().as_str()));
        let architects = architects.collect();
        let checks = spec.checks().iter().map(|it| Rule::from(it.rule().as_str())).collect();
        let running = spec.rules().iter().filter(|it| !it.commands().is_empty());
        let running = running.map(|it| Rule::from(it.name().as_str())).collect();
        Ok(Some(Self { arch, architects, checks, running, problems: OnceLock::new() }))
    }

    /// The files of the architects it names, from its root, as it names them.
    pub(crate) fn architects(&self) -> &[Path] {
        &self.architects
    }

    /// The text of the file at `path`, from its root.
    ///
    /// # Errors
    ///
    /// When it cannot be read.
    pub(crate) fn read(&self, path: &Path) -> Result<String> {
        self.arch.folder.text(&path.to_string())
    }

    /// Whether it checks with `rule`.
    pub(crate) fn checks(&self, rule: &Rule) -> bool {
        self.checks.contains(rule)
    }

    /// Those of its rules that run programs.
    pub(crate) fn running(&self) -> &[Rule] {
        &self.running
    }

    /// How many problems `check` finds without the rules that run programs, those accepted not counted, and one
    /// more when the spec is not written as `linter fmt` writes it; or why it cannot tell. It is asked once.
    pub(crate) fn problems(&self) -> Result<usize, String> {
        let found = || match self.arch.judge(Trust::Nothing) {
            Ok(checked) => Ok(checked.report.findings.len()),
            Err(error) => Err(format!("{error:#}")),
        };
        self.problems.get_or_init(found).clone()
    }

    /// How many problems are accepted.
    ///
    /// # Errors
    ///
    /// When what is accepted does not read.
    pub(crate) fn accepted(&self) -> Result<usize> {
        Ok(self.arch.kept.read::<Accepted>()?.map_or(0, |accepted| accepted.problems.len()))
    }
}

/// What the index of a repository knows of its files, and the notes kept on them.
pub(crate) struct Index(index::Index);

impl Index {
    /// The one of the repository `directory` is in, as its code is now. Downloads are kept in `cache`.
    ///
    /// # Errors
    ///
    /// When the code cannot be read.
    pub(crate) fn open(directory: &std::path::Path, cache: &Cache) -> Result<Self> {
        Ok(Self(index::Index::open(directory, cache)?))
    }

    /// The paths of the files of code at `path` or under it, tests aside.
    fn code(&self, path: &Path) -> Result<Vec<String>> {
        let files = file::db::under(&self.0.store, &path.to_string())?;
        let code = files.iter().filter(|file| !file.test && file.language.is_some());
        Ok(code.map(|file| file.path.clone()).collect())
    }

    /// Whether there is code at `path` or under it, tests aside.
    ///
    /// # Errors
    ///
    /// When the index cannot be read.
    pub(crate) fn has_code(&self, path: &Path) -> Result<bool> {
        Ok(!self.code(path)?.is_empty())
    }

    /// Forgets what `name` noted on the code of `subject`, tests aside; of all of the code, all it noted.
    ///
    /// # Errors
    ///
    /// When the index cannot be read or written.
    pub(crate) fn forget(&self, name: &Name, subject: &Subject) -> Result<()> {
        let files = match subject {
            Subject::Directory(path) => self.code(path)?,
            Subject::Whole => {
                let notes = note::db::by(&self.0.store, name.as_ref())?;
                notes.iter().map(|it| it.path.clone()).collect()
            }
        };
        note::db::forget(&self.0.store, name.as_ref(), &files)
    }
}
