//! What bytes are, by their SHA-256.

use std::{
    fmt::{self, Display, Formatter},
    str::FromStr,
};

use serde::{Deserialize, Deserializer, Serialize, Serializer, de};
use sha2::Digest as _;

use crate::{Malformed, Mismatch};

/// The SHA-256 of some bytes: what they are, whoever has them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Sha256([u8; 32]);

impl Sha256 {
    /// That of `bytes`.
    #[must_use]
    pub fn of(bytes: &[u8]) -> Self {
        Self(sha2::Sha256::digest(bytes).into())
    }

    /// Hash a stream without buffering the whole input.
    ///
    /// # Errors
    /// Returns the first read error from the stream.
    pub fn read(mut source: impl std::io::Read) -> std::io::Result<Self> {
        let mut digest = sha2::Sha256::new();
        std::io::copy(&mut source, &mut digest)?;
        Ok(Self(digest.finalize().into()))
    }

    /// That of `parts`, in their order, each with its length before it in 8 bytes, the most significant
    /// first: bytes moved from one part to the next make another.
    #[must_use]
    pub fn of_parts<'a>(parts: impl IntoIterator<Item = &'a [u8]>) -> Self {
        let mut digest = sha2::Sha256::new();
        for part in parts {
            digest.update((part.len() as u64).to_be_bytes());
            digest.update(part);
        }
        Self(digest.finalize().into())
    }

    /// Whether `bytes` are what it is.
    ///
    /// # Errors
    ///
    /// When they are not: what they are instead.
    pub fn check(&self, bytes: &[u8]) -> Result<(), Mismatch> {
        let found = Self::of(bytes);
        if found == *self {
            Ok(())
        } else {
            Err(Mismatch::new(self.to_string(), found.to_string()))
        }
    }
}

/// As its 32 bytes were kept.
impl From<[u8; 32]> for Sha256 {
    fn from(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }
}

/// Its 32 bytes, to keep.
impl From<Sha256> for [u8; 32] {
    fn from(sha256: Sha256) -> Self {
        sha256.0
    }
}

/// 64 hex digits, in either case.
impl FromStr for Sha256 {
    type Err = Malformed;

    fn from_str(text: &str) -> Result<Self, Malformed> {
        let mut bytes = [0; 32];
        hex::decode_to_slice(text, &mut bytes).map_err(|cause| Malformed::new(text, cause))?;
        Ok(Self(bytes))
    }
}

/// In lower-case hex, as `sha256sum` writes it.
impl Display for Sha256 {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.write_str(&hex::encode(self.0))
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

#[cfg(test)]
mod tests {
    use super::Sha256;

    /// The digest of nothing is FIPS 180-4's, written as `sha256sum` writes it, and read back in either case.
    #[test]
    fn is_written_and_read() {
        let empty = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
        assert_eq!(Sha256::of(b"").to_string(), empty);
        assert_eq!(empty.parse::<Sha256>().ok(), Some(Sha256::of(b"")));
        assert_eq!(empty.to_uppercase().parse::<Sha256>().ok(), Some(Sha256::of(b"")));
    }

    /// What is not 64 hex digits is refused, naming it.
    #[test]
    fn refuses_what_is_none() {
        for text in ["", "e3b0", &"g".repeat(64), &"0".repeat(66)] {
            let refused = text.parse::<Sha256>().err().map(|error| error.to_string());
            assert_eq!(refused, Some(format!("`{text}` is no SHA-256")));
        }
    }

    /// Parts are told apart where they end: those that run together into the same bytes make two.
    #[test]
    fn tells_parts_apart() {
        let (one, two): ([&[u8]; 2], [&[u8]; 2]) = ([b"ab", b"c"], [b"a", b"bc"]);
        assert_ne!(Sha256::of_parts(one), Sha256::of_parts(two));
        assert_eq!(Sha256::of_parts(one), Sha256::of_parts([b"ab".as_slice(), b"c"]));
        assert_ne!(Sha256::of_parts([b"".as_slice()]), Sha256::of_parts([]));
    }

    /// Bytes are checked against what they must be, and those that are another are told with both.
    #[test]
    fn checks_bytes() {
        let expected = Sha256::of(b"asked");
        let told = |bytes: &[u8]| expected.check(bytes).map_err(|error| error.to_string());
        assert_eq!(told(b"asked"), Ok(()));
        let refused = format!("expected sha256 {expected}, found {}", Sha256::of(b"answered"));
        assert_eq!(told(b"answered"), Err(refused));
    }
}
