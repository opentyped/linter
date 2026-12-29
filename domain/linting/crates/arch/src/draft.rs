//! A spec or lock replacement owns its draft until publication.
use std::{
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Result, ensure};
use error::Error;
use spec::Spec;

use crate::files::{Writable, bytes, check_spec, filesystem};

#[derive(Debug)]
pub(super) struct Draft<'a> {
    root: &'a Path,
    target: &'static str,
    original: Option<(Writable, Vec<u8>)>,
    path: PathBuf,
    file: Writable,
    content: &'a [u8],
    published: bool,
}

impl<'a> Draft<'a> {
    pub(super) fn replace(
        root: &'a Path,
        before: Option<&str>,
        text: &'a str,
        run: Option<i64>,
    ) -> Result<Self> {
        let draft = Self::write(root, Spec::FILE, text, run)?;
        check_spec(root, before)?;
        draft.publish()
    }

    pub(super) fn write(
        root: &'a Path,
        target: &'static str,
        text: &'a str,
        run: Option<i64>,
    ) -> Result<Self> {
        let destination = root.join(target);
        let path = match run {
            Some(id) => destination.with_file_name(store::local::proposal(id)),
            None => destination.with_added_extension("tmp"),
        };
        let original = match bytes(root, target)? {
            Some(data) => Some((Writable::open(&destination)?, data)),
            None => None,
        };
        let mut file = Writable::reserve(&path, original.as_ref().map(|(prior, _)| prior))?;
        let content = text.as_bytes();
        if let Err(cause) = file.write(content) {
            if file.matches(&path) {
                drop(fs::remove_file(&path));
            }
            return Err(filesystem(cause));
        }
        Ok(Self { root, target, original, path, file, content, published: false })
    }

    pub(super) fn verify(&self) -> Result<()> {
        let current = bytes(self.root, self.target)?;
        let unchanged = match (&self.original, current) {
            (Some((file, prior)), Some(data)) => {
                *prior == data && file.matches(&self.root.join(self.target))
            }
            (None, None) => true,
            _ => false,
        };
        ensure!(
            unchanged && self.file.contains(&self.path, self.content),
            Error::aborted(format!("{} or its draft changed during publication", self.target))
        );
        Ok(())
    }

    pub(super) fn publish(mut self) -> Result<Self> {
        self.verify()?;
        fs::rename(&self.path, self.root.join(self.target)).map_err(filesystem)?;
        self.published = true;
        Ok(self)
    }

    pub(super) fn verify_install(&self) -> Result<()> {
        ensure!(
            bytes(self.root, self.target)?.as_deref() == Some(self.content)
                && self.file.matches(&self.root.join(self.target)),
            Error::aborted(format!("{} changed during publication", self.target))
        );
        Ok(())
    }

    pub(super) fn restore(&self, before: Option<&str>, run: Option<i64>) -> Result<()> {
        if let Some(original) = before {
            let rollback = Draft::write(self.root, self.target, original, run)?;
            self.verify_install()?;
            return rollback.publish().map(drop);
        }
        self.verify_install()?;
        fs::remove_file(self.root.join(self.target)).map_err(filesystem)
    }
}

impl Drop for Draft<'_> {
    fn drop(&mut self) {
        if !self.published && self.file.contains(&self.path, self.content) {
            drop(fs::remove_file(&self.path));
        }
    }
}
