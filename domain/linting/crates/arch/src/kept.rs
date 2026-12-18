//! What is kept of a repository in files beside its code: its spec, what that is locked to, and
//! what was accepted.

use std::{fs, io::ErrorKind, path::PathBuf};

use anyhow::{Context as _, Result, ensure};
use source::{Cache, digest, is_remote};
use spec::{DigestMap, Lock, Spec, Stored};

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
        let lock: Lock = self.read()?.context("there is no arch.lock: run `linter lock`")?;
        let same = lock.spec().to_string() == digest(self.text.as_bytes());
        ensure!(same, "arch.spec changed since it was locked: run `linter lock` if it is meant");
        Ok(lock)
    }

    /// What each URL answered when it was last locked, whatever its spec was then; none when it never was.
    ///
    /// # Errors
    ///
    /// When `arch.lock` is there, but does not read.
    pub fn last(&self) -> Result<DigestMap> {
        Ok(self.read::<Lock>()?.map(|lock| lock.digests().clone()).unwrap_or_default())
    }

    /// What it would be locked to now: the spec as it is, each URL as `known` has it, and
    /// only the others as they answer.
    ///
    /// # Errors
    ///
    /// When the spec does not read, or a URL does not answer.
    pub(crate) fn current(&self, cache: &Cache, known: &DigestMap) -> Result<Lock> {
        let spec = self.spec()?;
        let mut digests = DigestMap::default();
        let urls = spec.modules().map(spec::Module::location).filter(|module| is_remote(module));
        for url in urls {
            let digest = match known.get(url) {
                Some(digest) => digest.clone(),
                None => cache.download(url)?.parse()?,
            };
            digests.keep(url, digest);
        }
        Ok(Lock::new(digest(self.text.as_bytes()).parse()?, digests))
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

    /// What is kept in its file of `T`; nothing when there is none.
    ///
    /// # Errors
    ///
    /// When it is there, but cannot be read, or does not read as a `T`.
    pub fn read<T: Stored>(&self) -> Result<Option<T>> {
        self.text_of(T::FILE)?.as_deref().map(str::parse).transpose()
    }

    /// Keeps `file` as its file of `T`.
    ///
    /// # Errors
    ///
    /// When it cannot be written.
    pub fn save<T: Stored>(&self, file: &T) -> Result<()> {
        self.write(T::FILE, &file.to_string())
    }

    /// Writes `text` as its file called `name`.
    pub(crate) fn write(&self, name: &str, text: &str) -> Result<()> {
        let path = self.root.join(name);
        path.parent().map_or(Ok(()), fs::create_dir_all)?;
        fs::write(path, text).with_context(|| name.to_owned())
    }

    /// The text of its file called `name`; nothing when there is none.
    fn text_of(&self, name: &str) -> Result<Option<String>> {
        match fs::read_to_string(self.root.join(name)) {
            Ok(text) => Ok(Some(text)),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error).with_context(|| name.to_owned()),
        }
    }
}
