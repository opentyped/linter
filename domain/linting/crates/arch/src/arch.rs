use std::{fs, path::Path, sync::Arc};

use anyhow::{Context as _, Result, ensure};
use host::{Findings, Programs, Project, Runner};
use source::{Cache, Files, Folder, Modules, engine};
use spec::{Lock, Spec};

use crate::{Accepted, Equipment, draft::Draft, kept::Kept};

/// Where what is kept of a repository is.
const HOME: &str = "arch";

/// What was beside the code up to 0.1.3, and where it belongs.
const OLD: [(&str, &str); 3] =
    [("arch.spec", Spec::FILE), ("arch.lock", Lock::FILE), ("arch.view", Accepted::FILE)];

/// Moves what is kept of the repository `directory` is in to where it belongs now; whether it had to.
///
/// # Errors
///
/// When a file cannot be moved.
pub fn settle(directory: &Path) -> Result<bool> {
    let directory = directory.canonicalize().with_context(|| directory.display().to_string())?;
    let is_old = |above: &&Path| above.join(OLD[0].0).is_file() && !above.join(Spec::FILE).exists();
    let Some(root) = directory.ancestors().find(is_old) else { return Ok(false) };
    fs::create_dir_all(root.join(HOME))?;
    for (from, to) in OLD.iter().filter(|(from, _)| root.join(from).is_file()) {
        fs::rename(root.join(from), root.join(to)).with_context(|| (*from).to_owned())?;
    }
    Ok(true)
}

/// A repository and what is wrong in it.
pub struct Checked {
    /// What was checked.
    pub project: Arc<Project>,
    /// What was found.
    pub findings: Findings,
}

impl Checked {
    /// All that is wrong, accepted.
    #[must_use]
    pub fn accepted(&self) -> Accepted {
        Accepted::new(&self.findings)
    }
}

/// The architecture of a repository: where that is, and what is kept of it.
pub struct Arch {
    /// Where it is.
    pub folder: Folder,
    /// Its spec, what that is locked to, and what was accepted.
    pub kept: Kept,
    cache: Cache,
}

impl Arch {
    /// The one `directory` is in: the nearest above it that has an `arch.spec`. Downloads
    /// are kept in `cache`.
    ///
    /// # Errors
    ///
    /// When there is none.
    pub fn open(directory: &Path, cache: &Cache) -> Result<Self> {
        let none = || format!("no {} in {} or above", Spec::FILE, directory.display());
        Self::find(directory, cache)?.with_context(none)
    }

    /// The same, or nothing.
    ///
    /// # Errors
    ///
    /// When its spec cannot be read.
    pub fn find(directory: &Path, cache: &Cache) -> Result<Option<Self>> {
        let directory =
            directory.canonicalize().with_context(|| directory.display().to_string())?;
        let root = directory.ancestors().find(|above| above.join(Spec::FILE).is_file());
        let Some(root) = root.map(Path::to_owned) else {
            let old = directory.ancestors().any(|above| above.join(OLD[0].0).is_file());
            ensure!(!old, "{} is in {HOME}/ since 0.1.4: `linter upgrade` moves it", OLD[0].0);
            return Ok(None);
        };
        let text = fs::read_to_string(root.join(Spec::FILE)).context(Spec::FILE)?;
        let kept = Kept { root: root.clone(), text };
        Ok(Some(Self { folder: Folder { root, directory }, kept, cache: cache.clone() }))
    }

    /// What its spec names, as it is in `lock`.
    ///
    /// # Errors
    ///
    /// When the spec does not read.
    pub fn equipment(&self, lock: &Lock) -> Result<Equipment> {
        Ok(Equipment { spec: self.kept.spec()?, modules: self.modules(lock) })
    }

    fn modules(&self, lock: &Lock) -> Modules {
        let locked = lock.modules.clone();
        Modules { root: self.folder.root.clone(), cache: self.cache.clone(), locked }
    }

    /// Its spec, to be changed.
    ///
    /// # Errors
    ///
    /// When what it was locked to does not read.
    pub fn draft(&mut self) -> Result<Draft<'_>> {
        let modules = self.modules(&self.kept.last()?);
        Ok(Draft { kept: &mut self.kept, modules })
    }

    /// What it would be locked to now: the spec as it is, each URL as `known` has it, and only the
    /// others as they answer.
    ///
    /// # Errors
    ///
    /// When the spec does not read, or a URL does not answer.
    pub fn current(&self, known: &Lock) -> Result<Lock> {
        self.kept.current(&self.cache, known)
    }

    /// Its spec and the graph of its code, with the languages as they are in `lock`.
    ///
    /// # Errors
    ///
    /// When the spec does not read, or a language is not what is locked.
    pub fn project(&self, lock: &Lock) -> Result<Project> {
        let equipment = self.equipment(lock)?;
        let Files { all, untracked } = Files::of(&self.folder.root)?;
        let graph = Arc::new(equipment.read(all)?);
        Ok(Project { root: self.folder.root.clone(), spec: equipment.spec, graph, untracked })
    }

    /// Runs every check, with the modules as they are in `lock`; those of rules that run
    /// `programs` too, or not. Nothing is known yet: see [`Self::judge`].
    ///
    /// # Errors
    ///
    /// When the spec does not work, or a module is not what is locked.
    pub fn check(&self, lock: &Lock, programs: Programs) -> Result<Checked> {
        let project = Arc::new(self.project(lock)?);
        let mut runner = Runner::new(engine()?, programs);
        let modules = self.modules(lock);
        for rule in &project.spec.rules {
            runner.load(rule, &modules.module(&rule.module)?)?;
        }
        let findings = runner.check(&project)?;
        Ok(Checked { project, findings })
    }

    /// Runs every check as it is locked, and sets aside what was known to be wrong.
    ///
    /// # Errors
    ///
    /// When it is not locked, or a check or `arch.accepted` does not work.
    pub fn judge(&self, programs: Programs) -> Result<Checked> {
        let mut checked = self.check(&self.kept.locked()?, programs)?;
        if let Some(accepted) = self.kept.accepted()? {
            accepted.know(&mut checked.findings);
        }
        Ok(checked)
    }
}
