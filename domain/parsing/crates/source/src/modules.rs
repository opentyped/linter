//! What reading a codebase takes that is loaded: languages, with their grammars and packs.

use std::{collections::BTreeMap, fs, path::PathBuf};

use anyhow::{Context as _, Result, ensure};
use lang::Definition;

use crate::cache::{Cache, digest, is_remote};

/// Where modules are had from: files below `root`, and what was downloaded.
#[derive(Clone, Debug)]
pub struct Modules {
    /// What paths are from.
    pub root: PathBuf,
    /// What was downloaded.
    pub cache: Cache,
    /// The SHA-256 each URL has to have.
    pub locked: BTreeMap<String, String>,
}

impl Modules {
    /// The bytes of `module`: a path from the root, or a URL as it is locked.
    ///
    /// # Errors
    ///
    /// When it is not there, or is another.
    pub fn module(&self, module: &str) -> Result<Vec<u8>> {
        if !is_remote(module) {
            return fs::read(self.root.join(module)).with_context(|| format!("reading {module}"));
        }
        let sha256 = self.locked.get(module);
        self.cache.get(module, sha256.with_context(|| format!("{module} is not locked"))?)
    }

    /// The language whose file `language` is.
    ///
    /// # Errors
    ///
    /// When it is none.
    pub fn definition(&self, language: &str) -> Result<Definition> {
        let text = String::from_utf8(self.module(language)?)?;
        text.parse::<Definition>().with_context(|| language.to_owned())
    }

    /// The bytes of `module`, which `language` names by its URL or its path from there. It has to
    /// be `sha256`, which only what is here can do without.
    pub(crate) fn beside(
        &self,
        language: &str,
        module: &str,
        sha256: Option<&str>,
    ) -> Result<Vec<u8>> {
        let beside = language.rsplit_once('/').map_or("", |(directory, _)| directory);
        let full = match beside {
            _ if is_remote(module) => module.to_owned(),
            "" => module.to_owned(),
            _ if module.starts_with('/') => module.to_owned(),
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
}
