use hash::Sha256;
use rusqlite::types::{FromSql, FromSqlError, FromSqlResult, ValueRef};
use sea_query::Value;

/// What the text of a declaration is known by: the SHA-256 of it, the same for the same text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct Digest(Sha256);

impl Digest {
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

impl From<Digest> for Value {
    fn from(digest: Digest) -> Self {
        <[u8; 32]>::from(digest.0).to_vec().into()
    }
}
