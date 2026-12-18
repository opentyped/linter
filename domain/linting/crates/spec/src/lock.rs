mod digests;

pub use digests::DigestMap;

use std::{
    fmt::{self, Display, Formatter},
    str::FromStr,
};

use anyhow::{Context as _, Error};
use download::Sha256;
use serde::{Deserialize, Serialize};

use crate::stored::Stored;

/// `arch.lock`: what a spec pins: its own SHA-256, and that of what each URL it names answered.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lock {
    spec: Sha256,
    #[serde(default, rename = "modules")]
    digests: DigestMap,
}

impl Lock {
    /// That of a spec of SHA-256 `spec`, whose URLs answered `digests`.
    #[must_use]
    pub fn new(spec: Sha256, digests: DigestMap) -> Self {
        Self { spec, digests }
    }

    /// The SHA-256 of the spec.
    #[must_use]
    pub fn spec(&self) -> Sha256 {
        self.spec
    }

    /// The SHA-256 of what each URL answered.
    #[must_use]
    pub fn digests(&self) -> &DigestMap {
        &self.digests
    }
}

impl Stored for Lock {
    const FILE: &'static str = "arch/arch.lock";
}

/// One is read from its TOML.
impl FromStr for Lock {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        toml::from_str(text).context("arch.lock does not read: run `linter lock`")
    }
}

/// Its text: TOML, under a line that says what writes it.
impl Display for Lock {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        // A SHA-256 and a map of them are always TOML.
        let Ok(toml) = toml::to_string(self) else { return Err(fmt::Error) };
        write!(f, "# Written by `linter lock`.\n{toml}")
    }
}

#[cfg(test)]
mod tests {
    use super::Lock;

    #[test]
    fn a_lock_is_written_as_it_is_read() -> anyhow::Result<()> {
        let digest = "0".repeat(64);
        let text = format!(
            "# Written by `linter lock`.\nspec = \"{digest}\"\n\n[modules]\n\"https://a.b/c.wasm\" = \"{digest}\"\n"
        );
        let lock: Lock = text.parse()?;
        assert_eq!((lock.to_string(), lock.digests().iter().count()), (text, 1));
        let refused = "spec = \"0\"".parse::<Lock>().err().map(|error| error.to_string());
        assert_eq!(refused.as_deref(), Some("arch.lock does not read: run `linter lock`"));
        Ok(())
    }

    #[test]
    fn a_digest_in_capitals_does_not_read() -> anyhow::Result<()> {
        let (upper, lower) = ("A".repeat(64), "a".repeat(64));
        let module = |digest: &str| {
            format!("spec = \"{lower}\"\n[modules]\n\"https://a.b/c.wasm\" = \"{digest}\"\n")
        };
        for text in [format!("spec = \"{upper}\"\n"), module(&upper)] {
            let refused = text.parse::<Lock>().err().map(|error| error.to_string());
            assert_eq!(
                refused.as_deref(),
                Some("arch.lock does not read: run `linter lock`"),
                "{text}"
            );
        }
        module(&lower).parse::<Lock>()?;
        Ok(())
    }
}
