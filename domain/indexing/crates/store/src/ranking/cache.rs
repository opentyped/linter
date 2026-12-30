//! Reconcile complete record sets with the project's passage cache.
use super::{
    digests::{CODE, DigestMap},
    encoder::Encoder,
    record::Record,
    vectors::Vectors,
};
use crate::{database::Database, local};
use anyhow::{Result, ensure};
use rusqlite::{Connection, Transaction, TransactionBehavior};
use std::path::Path;

// Text-only reads can prune an existing cache but never initialize a project.
pub(crate) fn project(root: &Path, encoder: Option<&dyn Encoder>) -> Result<Option<Database>> {
    let directory = root.join(local::LOCAL);
    if local::inspect(&directory)?.is_none()
        && (encoder.is_none() || !root.join(local::PROJECT).try_exists()?)
    {
        return Ok(None);
    }
    local::runtime(root)?;
    Ok(Some(Database::open_in(&directory, None)?))
}

/// Replace all origins of one knowledge kind, returning the number of new vectors.
/// Pass the complete collection, including records hidden by search filters. An empty
/// slice removes this kind. Without an encoder, retain shared hits and prune stale origins.
/// If called inside a transaction, the caller must roll it back on failure.
///
/// # Errors
/// Invalid or reserved kind, encoder failure, or an inaccessible cache.
pub fn reconcile<T>(
    on: &Connection,
    kind: &str,
    records: &[Record<T>],
    encoder: Option<&dyn Encoder>,
) -> Result<usize> {
    ensure!(
        !kind.trim().is_empty() && !CODE.contains(&kind),
        error::Error::invalid_argument("expected a knowledge kind")
    );
    let inputs = DigestMap::records(kind, records);
    let transaction = on
        .is_autocommit()
        .then(|| Transaction::new_unchecked(on, TransactionBehavior::Immediate))
        .transpose()?;
    let count = Vectors::from(on).replace(&[kind], encoder, inputs)?;
    if let Some(tx) = transaction {
        tx.commit()?;
    }
    Ok(count)
}
