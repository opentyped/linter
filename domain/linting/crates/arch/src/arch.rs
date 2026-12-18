use std::{fs, io::ErrorKind, path::Path, sync::Arc};

use anyhow::{Context as _, Result, ensure};
use host::{Finding, ModuleMap, Report, Repository, Trust};
use source::{Cache, Folder, Modules, digest, engine};
use spec::{Digest, Lock, Rule, Spec, Stored};

use crate::{Accepted, Unlocked, read::read, upgrade::OLD_SPEC};

/// The architecture of a repository: where it is, the text of its spec, and the files kept beside it in `arch/`.
pub struct Arch {
    /// Where it is.
    pub folder: Folder,
    /// Its spec's text.
    pub(crate) text: String,
    /// What was fetched of what its spec names.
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
            let old = Folder::find(directory, |above| above.join(OLD_SPEC).is_file())?.is_some();
            ensure!(!old, "{OLD_SPEC} is in arch/ since 0.1.4: `linter upgrade` moves it");
            return Ok(None);
        };
        let text = fs::read_to_string(folder.root.join(Spec::FILE)).context(Spec::FILE)?;
        Ok(Some(Self { folder, text, cache: cache.clone() }))
    }

    /// Its spec's text.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Its spec.
    ///
    /// # Errors
    ///
    /// When it does not read.
    pub fn spec(&self) -> Result<Spec> {
        Ok(self.text.parse()?)
    }

    /// What is kept in its file of `T`; nothing when there is none.
    ///
    /// # Errors
    ///
    /// When it is there, but cannot be read, or does not read as a `T`.
    pub fn read<T: Stored>(&self) -> Result<Option<T>> {
        let text = match fs::read_to_string(self.folder.root.join(T::FILE)) {
            Ok(text) => text,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error).context(T::FILE),
        };
        text.parse().map(Some)
    }

    /// Keeps `file` as its file of `T`.
    ///
    /// # Errors
    ///
    /// When it cannot be written.
    pub fn save<T: Stored>(&self, file: &T) -> Result<()> {
        write(&self.folder.root, T::FILE, &file.to_string())
    }

    /// What its spec is locked to: the lock of its very text, or why there is none.
    ///
    /// # Errors
    ///
    /// When `arch.lock` is there, and cannot be read.
    pub fn locked(&self) -> Result<Result<Lock, Unlocked>> {
        let Some(lock) = self.read::<Lock>()? else { return Ok(Err(Unlocked::Missing)) };
        let same = lock.spec().to_string() == digest(self.text.as_bytes());
        Ok(if same { Ok(lock) } else { Err(Unlocked::Changed) })
    }

    /// Writes `text` as its spec, when it is another; whether it was.
    ///
    /// # Errors
    ///
    /// When `arch.spec` cannot be written.
    pub fn rewrite(&mut self, text: String) -> Result<bool> {
        if text == self.text {
            return Ok(false);
        }
        write(&self.folder.root, Spec::FILE, &text)?;
        self.text = text;
        Ok(true)
    }

    /// Where the modules its spec names are had from, as `digests` pins them: those at a URL only when it does.
    pub(crate) fn modules<'a>(
        &self,
        digests: impl IntoIterator<Item = (&'a String, &'a Digest)>,
    ) -> Modules {
        let locked =
            digests.into_iter().map(|(url, digest)| (url.clone(), digest.to_string())).collect();
        Modules { root: self.folder.root.clone(), cache: self.cache.clone(), locked }
    }

    /// What is read for a check: its spec, and the graph of its code, in the languages as they are locked.
    ///
    /// # Errors
    ///
    /// When it is not locked, the spec does not read, or a language is not what is locked.
    pub fn project(&self) -> Result<Repository> {
        let modules = self.modules(self.locked()??.digests());
        read(self.spec()?, &modules)
    }

    /// What every check finds, with the modules as they are locked, as far as `trust` lets. Nothing is known yet:
    /// see [`Self::check`].
    ///
    /// # Errors
    ///
    /// When it is not locked, the spec does not work, or a module is not what is locked.
    pub fn lint(&self, trust: Trust) -> Result<Report> {
        let modules = self.modules(self.locked()??.digests());
        let project = Arc::new(read(self.spec()?, &modules)?);
        let read = |rule: &Rule| modules.module(rule.source().as_str());
        let rules = ModuleMap::load(&engine()?, project.spec.rules(), read)?;
        host::lint(&project, &rules, trust)
    }

    /// What every check finds, with what was accepted set aside, and the spec itself held to its one form: what
    /// `linter check` tells.
    ///
    /// # Errors
    ///
    /// When it is not locked, or a check or `arch.accepted` does not work.
    pub fn check(&self, trust: Trust) -> Result<Report> {
        let mut report = self.lint(trust)?;
        if let Some(accepted) = self.read::<Accepted>()? {
            accepted.settle(&mut report);
        }
        if spec::format(&self.text)? != self.text {
            let message = "is not written as `linter fmt` writes it".to_owned();
            let finding = Finding::new("spec", Spec::FILE, None, message).hint("linter fmt");
            report.findings.push(finding);
        }
        Ok(report)
    }
}

/// Writes `text` as the file `name` of the repository at `root`, making the directory it is in first.
pub(crate) fn write(root: &Path, name: &str, text: &str) -> Result<()> {
    let path = root.join(name);
    path.parent().map_or(Ok(()), fs::create_dir_all)?;
    fs::write(path, text).with_context(|| name.to_owned())
}
