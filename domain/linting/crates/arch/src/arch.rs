use std::{fs, path::Path, sync::Arc};

use anyhow::{Context as _, Result, ensure};
use host::{Finding, ModuleMap, Report, Repository, Trust};
use source::{Cache, Files, Folder, Modules, engine};
use spec::{DigestMap, Lock, Rule, Spec, Stored};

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
    let is_old = |above: &Path| above.join(OLD[0].0).is_file() && !above.join(Spec::FILE).exists();
    let Some(Folder { root, .. }) = Folder::find(directory, is_old)? else { return Ok(false) };
    fs::create_dir_all(root.join(HOME))?;
    for (from, to) in OLD.iter().filter(|(from, _)| root.join(from).is_file()) {
        fs::rename(root.join(from), root.join(to)).with_context(|| (*from).to_owned())?;
    }
    Ok(true)
}

/// A repository and what is wrong in it.
pub struct Checked {
    /// What was checked.
    pub repository: Arc<Repository>,
    /// What was found.
    pub report: Report,
}

impl Checked {
    /// All that is wrong, accepted.
    #[must_use]
    pub fn accepted(&self) -> Accepted {
        self.report.all().collect()
    }
}

/// The architecture of a repository: where that is, and what is kept of it.
pub struct Arch {
    /// Where it is.
    pub folder: Folder,
    /// Its spec, what that is locked to, and what was accepted.
    pub kept: Kept,
    pub(crate) cache: Cache,
}

impl Arch {
    /// The one `directory` is in: the nearest above it that has an `arch.spec`. Downloads
    /// are kept in `cache`.
    ///
    /// # Errors
    ///
    /// When there is none.
    pub fn open(directory: &Path, cache: &Cache) -> Result<Self> {
        let none = || {
            let place = directory.display();
            format!("no {} in {place} or above: `linter init` writes one", Spec::FILE)
        };
        Self::find(directory, cache)?.with_context(none)
    }

    /// The same, or nothing.
    ///
    /// # Errors
    ///
    /// When its spec cannot be read.
    pub fn find(directory: &Path, cache: &Cache) -> Result<Option<Self>> {
        let Some(folder) = Folder::find(directory, |above| above.join(Spec::FILE).is_file())?
        else {
            let old = Folder::find(directory, |above| above.join(OLD[0].0).is_file())?.is_some();
            ensure!(!old, "{} is in {HOME}/ since 0.1.4: `linter upgrade` moves it", OLD[0].0);
            return Ok(None);
        };
        let root = folder.root.clone();
        let text = fs::read_to_string(root.join(Spec::FILE)).context(Spec::FILE)?;
        let kept = Kept { root, text };
        Ok(Some(Self { folder, kept, cache: cache.clone() }))
    }

    /// What its spec names, as `digests` pin it.
    ///
    /// # Errors
    ///
    /// When the spec does not read.
    pub fn equipment(&self, digests: &DigestMap) -> Result<Equipment> {
        Ok(Equipment { spec: self.kept.spec()?, modules: self.modules(digests) })
    }

    fn modules(&self, digests: &DigestMap) -> Modules {
        let locked =
            digests.iter().map(|(url, digest)| (url.clone(), digest.to_string())).collect();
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
    pub fn current(&self, known: &DigestMap) -> Result<Lock> {
        self.kept.current(&self.cache, known)
    }

    /// Its spec and the graph of its code, with the languages as `digests` pin them.
    ///
    /// # Errors
    ///
    /// When the spec does not read, or a language is not what is locked.
    pub fn repository(&self, digests: &DigestMap) -> Result<Repository> {
        let equipment = self.equipment(digests)?;
        let Files { all, untracked } = Files::of(&self.folder.root)?;
        let graph = Arc::new(equipment.read(all)?);
        let (root, spec, untracked) =
            (self.folder.root.clone(), equipment.spec, untracked.into_iter().collect());
        Ok(Repository { root, spec, graph, untracked })
    }

    /// Runs every check, with the modules as `digests` pin them, as far as `trust` lets.
    /// Nothing is known yet: see [`Self::judge`].
    ///
    /// # Errors
    ///
    /// When the spec does not work, or a module is not what is locked.
    pub fn check(&self, digests: &DigestMap, trust: Trust) -> Result<Checked> {
        let repository = Arc::new(self.repository(digests)?);
        let (engine, modules) = (engine()?, self.modules(digests));
        let read = |rule: &Rule| modules.module(rule.location().as_str());
        let modules = ModuleMap::load(&engine, repository.spec.rules(), read)?;
        let report = host::lint(&repository, &modules, trust)?;
        Ok(Checked { repository, report })
    }

    /// Runs every check as it is locked, and sets aside what was known to be wrong.
    ///
    /// # Errors
    ///
    /// When it is not locked, or a check or `arch.accepted` does not work.
    pub fn judge(&self, trust: Trust) -> Result<Checked> {
        let mut checked = self.check(self.kept.locked()?.digests(), trust)?;
        if let Some(accepted) = self.kept.read::<Accepted>()? {
            accepted.know(&mut checked.report);
        }
        if !self.kept.is_formatted()? {
            let message = "is not written as `linter fmt` writes it".to_owned();
            let finding = Finding::new("spec", Spec::FILE, None, message).hint("linter fmt");
            checked.report.findings.push(finding);
        }
        Ok(checked)
    }
}
