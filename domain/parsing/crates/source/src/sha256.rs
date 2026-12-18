//! What bytes are, by their SHA-256.

use std::{
    fmt::{self, Display, Formatter},
    str::FromStr,
};

use anyhow::{Error, Result, ensure};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de};
use sha2::Digest as _;

/// The SHA-256 of some bytes: what they are, whoever has them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Sha256([u8; 32]);

impl Sha256 {
    /// That of `bytes`.
    #[must_use]
    pub fn of(bytes: &[u8]) -> Self {
        Self(sha2::Sha256::digest(bytes).into())
    }
}

/// 64 hex digits.
impl FromStr for Sha256 {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self> {
        let whole = text.len() == 64 && text.bytes().all(|digit| digit.is_ascii_hexdigit());
        ensure!(whole, "`{text}` is no SHA-256");
        let mut bytes = [0; 32];
        for (byte, pair) in bytes.iter_mut().zip(text.as_bytes().chunks(2)) {
            *byte = u8::from_str_radix(str::from_utf8(pair)?, 16)?;
        }
        Ok(Self(bytes))
    }
}

/// In hex, as `sha256sum` writes it.
impl Display for Sha256 {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        self.0.iter().try_for_each(|byte| write!(f, "{byte:02x}"))
    }
}

/// As its hex digits.
impl Serialize for Sha256 {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

/// From its hex digits as it writes them, in lower case. What a person writes, or another tool gives, is read in
/// either case, by `FromStr`; what was serialized is read back only as it was written.
impl<'de> Deserialize<'de> for Sha256 {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        if text.bytes().any(|digit| digit.is_ascii_uppercase()) {
            return Err(de::Error::custom(format!(
                "`{text}` is no SHA-256 as it is written: in lower case"
            )));
        }
        text.parse().map_err(de::Error::custom)
    }
}
