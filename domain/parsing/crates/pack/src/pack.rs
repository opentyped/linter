use crate::{Fit, Manifest, Text, Workspace, contract::aliases::Settings};
use anyhow::{Result, bail};

/// Functions exported by a package reader.
#[derive(Clone, Copy)]
pub struct Pack {
    /// Read the manifest with ancestor manifests ordered nearest first.
    pub manifest: fn(&Text, &[Text]) -> Result<Manifest>,
    /// Read a standalone workspace file.
    pub workspace: fn(&Text) -> Result<Workspace>,
    /// Resolve aliases from a named configuration file.
    pub alias_file: fn(&str, &Text) -> Result<Settings>,
    /// Check a package version against a requirement.
    pub fits: fn(Option<&str>, &str) -> Fit,
}

impl Pack {
    /// Fallbacks for operations a reader does not provide.
    pub const DEFAULT: Self = Self {
        manifest: |_, _| bail!("there is no manifest to read"),
        workspace: |_| bail!("this manager has no such file"),
        alias_file: |_, _| bail!("nothing here has such names"),
        fits: |_, _| Fit::Unknown,
    };
}
