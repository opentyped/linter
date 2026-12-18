//! Where this program keeps what it fetches.

use std::{
    env,
    path::{Path, PathBuf},
};

use anyhow::{Context as _, Result};

/// The directory this program keeps what it fetches in, which others keep in too.
#[derive(Clone, Debug)]
pub struct Cache(PathBuf);

impl Cache {
    /// The one of who runs it: in `XDG_CACHE_HOME`, else in `$HOME/.cache`.
    ///
    /// # Errors
    ///
    /// When neither says where.
    pub fn locate() -> Result<Self> {
        let home = || Some(PathBuf::from(env::var_os("HOME")?).join(".cache"));
        // One that is empty or relative is none: https://specifications.freedesktop.org/basedir-spec
        let cache = env::var_os("XDG_CACHE_HOME").map(PathBuf::from);
        let cache = cache.filter(|cache| cache.is_absolute()).or_else(home);
        let cache = cache.context("neither XDG_CACHE_HOME nor HOME is set")?;
        Ok(Self(cache.join("opentyped/linter")))
    }

    /// Where it is.
    #[must_use]
    pub fn directory(&self) -> &Path {
        &self.0
    }
}
