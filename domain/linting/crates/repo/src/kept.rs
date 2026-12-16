//! What is kept of a repository in files beside its code: its spec, what that is locked to, and
//! what was last seen.

use std::{fs, io::ErrorKind, path::PathBuf};

use anyhow::{Context as _, Result, ensure};
use spec::{Lock, Spec};
use view::View;

use crate::cache::{Cache, digest, is_remote};

/// The spec as it is written, and what is beside it.
pub struct Kept {
    pub(crate) root: PathBuf,
    /// The spec's text.
    pub(crate) text: String,
}

impl Kept {
    /// Its spec.
    ///
    /// # Errors
    ///
    /// When it does not read.
    pub fn spec(&self) -> Result<Spec> {
        Spec::parse(&self.text)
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

    /// What it was last locked to, whatever its spec was then; nothing when it never was.
    ///
    /// # Errors
    ///
    /// When `arch.lock` is there, but does not read.
    pub fn last(&self) -> Result<Lock> {
        let text = self.read(Lock::FILE)?;
        Ok(text.as_deref().map(Lock::parse).transpose()?.unwrap_or_default())
    }

    /// What it would be locked to now: the spec as it is, each URL as `known` has it, and
    /// only the others as they answer.
    ///
    /// # Errors
    ///
    /// When the spec does not read, or a URL does not answer.
    pub(crate) fn current(&self, cache: &Cache, known: &Lock) -> Result<Lock> {
        let spec = self.spec()?;
        let mut lock = Lock { spec: digest(self.text.as_bytes()), ..Lock::default() };
        for module in spec.modules().filter(|module| is_remote(module)) {
            let sha256 = match known.modules.get(module) {
                Some(sha256) => sha256.clone(),
                None => cache.download(module)?,
            };
            lock.modules.insert(module.to_owned(), sha256);
        }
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

    /// What was last seen of it, when that is kept.
    ///
    /// # Errors
    ///
    /// When `arch.view` is there, but does not read.
    pub fn seen(&self) -> Result<Option<View>> {
        self.read(View::FILE)?.as_deref().map(View::parse).transpose()
    }

    /// Keeps `view` as what was last seen.
    ///
    /// # Errors
    ///
    /// When `arch.view` cannot be written.
    pub fn see(&self, view: &View) -> Result<()> {
        self.write(View::FILE, &view.text())
    }

    /// Writes `text` as its file called `name`.
    pub(crate) fn write(&self, name: &str, text: &str) -> Result<()> {
        let path = self.root.join(name);
        path.parent().map_or(Ok(()), fs::create_dir_all)?;
        fs::write(path, text).with_context(|| name.to_owned())
    }

    /// The text of its file called `name`; nothing when there is none.
    fn read(&self, name: &str) -> Result<Option<String>> {
        match fs::read_to_string(self.root.join(name)) {
            Ok(text) => Ok(Some(text)),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error).with_context(|| name.to_owned()),
        }
    }
}
