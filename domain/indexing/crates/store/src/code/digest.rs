//! What the text of a declaration is known by: the same for the same text.

use rusqlite::types::{FromSql, FromSqlError, FromSqlResult, ValueRef};
use sea_query::Value;
use sha2::{Digest as _, Sha256};

/// One: the SHA-256 of the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct Digest([u8; 32]);

impl Digest {
    /// That of `text`.
    pub(crate) fn of(text: &str) -> Self {
        Self(Sha256::digest(text).into())
    }
}

impl FromSql for Digest {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        let bytes = value.as_blob()?;
        match bytes.try_into() {
            Ok(digest) => Ok(Self(digest)),
            Err(_) => {
                Err(FromSqlError::InvalidBlobSize { expected_size: 32, blob_size: bytes.len() })
            }
        }
    }
}

impl From<Digest> for Value {
    fn from(digest: Digest) -> Self {
        digest.0.to_vec().into()
    }
}
