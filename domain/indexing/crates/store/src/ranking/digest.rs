use hash::Sha256;
use rusqlite::types::{FromSql, FromSqlError, FromSqlResult, ValueRef};

/// The SHA-256 of the exact text submitted to the encoder.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct Digest(Sha256);

impl Digest {
    pub(crate) fn bytes(self) -> [u8; 32] {
        self.0.into()
    }

    /// That of `text`.
    pub(crate) fn of(text: &str) -> Self {
        Self(Sha256::of(text.as_bytes()))
    }
}

impl FromSql for Digest {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        let bytes = value.as_blob()?;
        match <[u8; 32]>::try_from(bytes) {
            Ok(digest) => Ok(Self(Sha256::from(digest))),
            Err(_) => {
                Err(FromSqlError::InvalidBlobSize { expected_size: 32, blob_size: bytes.len() })
            }
        }
    }
}
