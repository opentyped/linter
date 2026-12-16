use std::collections::BTreeMap;

use anyhow::{Context as _, Result};
use serde::{Deserialize, Serialize};

/// `arch.lock`: the spec and the remote modules a check runs with, by SHA-256.
#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lock {
    /// The SHA-256 of `arch.spec`.
    pub spec: String,
    /// The SHA-256 of what each URL answered.
    #[serde(default)]
    pub modules: BTreeMap<String, String>,
}

impl Lock {
    /// Its file's name.
    pub const FILE: &str = "arch/arch.lock";

    /// Reads `text`.
    ///
    /// # Errors
    ///
    /// When it is not a lock.
    pub fn parse(text: &str) -> Result<Self> {
        toml::from_str(text).context("arch.lock does not read: run `linter lock`")
    }

    /// The file's text.
    ///
    /// # Errors
    ///
    /// When it cannot be written as TOML.
    pub fn text(&self) -> Result<String> {
        Ok(format!("# Written by `linter lock`.\n{}", toml::to_string(self)?))
    }
}
