//! Keep the complete set of project files until every move has been verified.
//! The record is installed before the first link and removed in one operation.

#[cfg(unix)]
use std::os::unix::fs::MetadataExt as _;
use std::{
    collections::BTreeMap,
    fs::{self, File},
    path::Path,
};

use anyhow::{Context as _, Result, ensure};
use error::Error;
use hash::Sha256;
use same_file::Handle;
use serde::{Deserialize, Serialize};
use store::local::UPGRADE;

use crate::{
    draft::Draft,
    files::{bytes, regular},
};

#[derive(Deserialize, Serialize, PartialEq)]
pub(super) struct Inventory(BTreeMap<String, Original>);

#[derive(Deserialize, Serialize, PartialEq)]
struct Original {
    #[cfg(unix)]
    device: u64,
    #[cfg(unix)]
    inode: u64,
    digest: Sha256,
}

impl Inventory {
    pub(super) fn load(directory: &Path) -> Result<Option<(Self, Handle)>> {
        let handle = regular(directory, UPGRADE)?
            .then(|| Handle::from_path(directory.join(UPGRADE)))
            .transpose()?;
        let invalid = || Error::failed_precondition("invalid upgrade record");
        let (body, handle) = match (bytes(directory, UPGRADE)?, handle) {
            (None, None) => return Ok(None),
            (Some(body), Some(handle)) => (body, handle),
            _ => return Err(invalid().into()),
        };
        let inventory: Self = serde_json::from_slice(&body).with_context(invalid)?;
        ensure!(!inventory.0.is_empty() && serde_json::to_vec(&inventory)? == body, invalid());
        Ok(Some((inventory, handle)))
    }

    pub(super) fn includes(&self, name: &str) -> bool {
        self.0.contains_key(name)
    }

    pub(super) fn capture<'a>(files: impl Iterator<Item = (&'a str, &'a File)>) -> Result<Self> {
        let mut inventory = BTreeMap::new();
        for (name, file) in files {
            let digest = Sha256::read(file)?;
            #[cfg(unix)]
            let original = {
                let info = file.metadata()?;
                Original { device: info.dev(), inode: info.ino(), digest }
            };
            #[cfg(not(unix))]
            let original = Original { digest };
            inventory.insert(name.to_owned(), original);
        }
        Ok(Self(inventory))
    }

    pub(super) fn begin(&self, directory: &Path, prior: Option<Handle>) -> Result<Recovery> {
        let content = serde_json::to_string(self)?;
        let handle = match prior {
            Some(handle) => handle,
            None => prepare(directory, &content)?,
        };
        let recovery = Recovery { handle, content };
        recovery.verify(directory)?;
        Ok(recovery)
    }
}

fn prepare(directory: &Path, content: &str) -> Result<Handle> {
    // A kill while writing a draft precedes any change to the original names.
    let pending = format!("{UPGRADE}.tmp");
    if let Some(partial) = bytes(directory, &pending)? {
        ensure!(
            content.as_bytes().starts_with(&partial),
            Error::failed_precondition("unrecognized upgrade draft")
        );
        fs::remove_file(directory.join(&pending))?;
    }
    let draft = Draft::write(directory, UPGRADE, content, None)?;
    ensure!(!regular(directory, UPGRADE)?, Error::aborted("an upgrade record appeared"));
    let handle = Handle::from_path(directory.join(pending))?;
    draft.publish()?;
    Ok(handle)
}

pub(super) struct Recovery {
    handle: Handle,
    content: String,
}

impl Recovery {
    pub(super) fn verify(&self, directory: &Path) -> Result<()> {
        ensure!(
            bytes(directory, UPGRADE)?.as_deref() == Some(self.content.as_bytes())
                && Handle::from_path(directory.join(UPGRADE))? == self.handle,
            Error::aborted("the upgrade record changed")
        );
        Ok(())
    }

    pub(super) fn finish(self, directory: &Path) -> Result<()> {
        self.verify(directory)?;
        fs::remove_file(directory.join(UPGRADE))?;
        Ok(())
    }
}
