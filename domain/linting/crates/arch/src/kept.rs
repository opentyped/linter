//! What is kept of a repository in files beside its code: its spec, what that is locked to, and
//! what was accepted.

use std::{fs, io::ErrorKind, path::PathBuf};

use anyhow::{Context as _, Result, ensure};
use source::{Cache, digest, is_remote};
use spec::{Lock, Spec};

use crate::Accepted;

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
        Ok(self.text.parse()?)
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
        let urls = spec.modules().map(spec::Location::as_str).filter(|module| is_remote(module));
        for module in urls {
            let sha256 = match known.modules.get(module) {
                Some(sha256) => sha256.clone(),
                None => cache.download(module)?,
            };
            lock.modules.insert(module.to_owned(), sha256);
        }
        Ok(lock)
    }

    /// Writes its spec in the one form it has, when it is in another; whether it was.
    ///
    /// # Errors
    ///
    /// When it is no KDL, or cannot be written.
    pub fn format(&mut self) -> Result<bool> {
        let formatted = spec::format(&self.text)?;
        if formatted == self.text {
            return Ok(false);
        }
        self.text = formatted;
        self.keep()?;
        Ok(true)
    }

    /// Whether its spec is written in the one form it has.
    ///
    /// # Errors
    ///
    /// When it is no KDL.
    pub fn is_formatted(&self) -> Result<bool> {
        Ok(spec::format(&self.text)? == self.text)
    }

    /// Writes its spec as it is; that.
    ///
    /// # Errors
    ///
    /// When `arch.spec` cannot be written.
    pub fn keep(&self) -> Result<&str> {
        self.write(Spec::FILE, &self.text)?;
        Ok(&self.text)
    }

    /// Locks it to `lock`.
    ///
    /// # Errors
    ///
    /// When `arch.lock` cannot be written.
    pub fn lock(&self, lock: &Lock) -> Result<()> {
        self.write(Lock::FILE, &lock.text()?)
    }

    /// What was accepted, when something was.
    ///
    /// # Errors
    ///
    /// When `arch.accepted` is there, but does not read.
    pub fn accepted(&self) -> Result<Option<Accepted>> {
        self.read(Accepted::FILE)?.as_deref().map(Accepted::parse).transpose()
    }

    /// Keeps `view` as what was accepted.
    ///
    /// # Errors
    ///
    /// When `arch.accepted` cannot be written.
    pub fn accept(&self, accepted: &Accepted) -> Result<()> {
        self.write(Accepted::FILE, &accepted.text())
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
