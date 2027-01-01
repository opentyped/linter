use anyhow::Result;
use error::Error;
use serde::Serialize;
use std::{collections::BTreeMap, path::Path};

use super::{input::file_field, rejection::Rejection};
use crate::{folders::Folders, tracked};

pub(super) type Hashes = BTreeMap<String, String>;

#[derive(Clone, Debug, Serialize, utoipa::ToSchema)]
#[schema(as = DocumentLinks)]
pub(super) struct Links {
    pub(super) files: Vec<String>,
    pub(super) location: String,
    pub(super) folders: Vec<String>,
}

#[derive(Clone, Debug, Serialize, utoipa::ToSchema)]
#[schema(as = DocumentPreview)]
pub(super) struct DocPreview {
    pub(super) title: String,
    /// Whitespace-separated words in the Markdown source, including headings and code.
    words: usize,
}

/// Title shown for a Markdown document, including a cited source in a graph.
#[must_use]
pub fn title(body: &str) -> &str {
    let first = body.trim().lines().next().unwrap_or_default();
    first.strip_prefix("# ").unwrap_or(first).trim()
}

impl DocPreview {
    pub(super) fn from_body(body: &str) -> Self {
        Self { title: title(body).to_owned(), words: body.split_whitespace().count() }
    }
}

#[derive(Serialize)]
pub(super) struct Evidence {
    #[serde(flatten)]
    pub(super) links: Links,
    pub(super) hashes: Hashes,
}

impl Evidence {
    pub(super) fn changed(&self, live: &Hashes) -> Vec<String> {
        let mut paths: Vec<_> = self
            .hashes
            .keys()
            .chain(live.keys())
            .filter(|p| self.hashes.get(*p) != live.get(*p))
            .cloned()
            .collect();
        paths.sort();
        paths.dedup();
        paths
    }
}

/// Each operation observes a path once, including paths shared by several documents.
pub(super) struct Sources<'a> {
    root: &'a Path,
    folders: Folders,
    seen: BTreeMap<String, Result<Option<String>>>,
    // A batch shares Git membership and file observations. Never reuse them across reads.
    directory_hashes: Hashes,
}

impl<'a> Sources<'a> {
    pub(super) fn new(root: &'a Path, discover: bool) -> Result<Self> {
        let folders = if discover { Folders::discover(root)? } else { Folders::default() };
        Ok(Self { root, folders, seen: BTreeMap::new(), directory_hashes: Hashes::new() })
    }

    pub(super) fn folders(&self) -> Vec<String> {
        self.folders.folders()
    }

    pub(super) fn covers(&self, links: &Links, path: &str) -> bool {
        links.files.iter().any(|file| file == path)
            || self.folders.listed(path)
                && links.folders.iter().any(|folder| {
                    if folder == "." {
                        !Path::new(path).starts_with(crate::local::PROJECT)
                    } else {
                        Path::new(path).starts_with(folder)
                    }
                })
    }

    pub(super) fn observe(&mut self, links: &Links) -> Hashes {
        let mut live = Hashes::new();
        for path in &links.files {
            live.insert(
                path.clone(),
                Self::hash(self.root, &mut self.seen, path)
                    .as_ref()
                    .ok()
                    .and_then(Option::as_ref)
                    .cloned()
                    .unwrap_or_default(),
            );
        }
        for folder in &links.folders {
            live.insert(folder.clone(), self.folder(folder));
        }
        // Short review markers live in Git. Revision guards and member hashes stay full length.
        for digest in live.values_mut() {
            digest.truncate(16);
        }
        live
    }

    // Reads mark unreadable evidence stale. Keep the cause for a subsequent save.
    fn hash<'cache>(
        root: &Path,
        seen: &'cache mut BTreeMap<String, Result<Option<String>>>,
        path: &str,
    ) -> &'cache Result<Option<String>> {
        seen.entry(path.to_owned()).or_insert_with(|| tracked::observed(root, path))
    }

    fn folder(&mut self, folder: &str) -> String {
        if let Some(digest) = self.directory_hashes.get(folder) {
            return digest.clone();
        }
        for path in tracked::members(&self.folders, folder) {
            if Self::hash(self.root, &mut self.seen, path).is_err() {
                return String::new();
            }
        }
        let digest = tracked::directory_digest(&self.folders, folder, |path| {
            self.seen[path].as_ref().ok()?.as_deref().map(str::as_bytes)
        })
        .unwrap_or_default();
        if !digest.is_empty() {
            self.directory_hashes.insert(folder.to_owned(), digest.clone());
        }
        digest
    }

    pub(super) fn capture(
        &mut self,
        files: Vec<String>,
        location: String,
        folders: Vec<String>,
    ) -> Result<Evidence> {
        if location != "." && self.folders.members(&location).next().is_none() {
            return Err(self.failure(&location, "location", Rejection::MissingFolder).into());
        }
        let mut links = Links { files, location, folders };
        let hashes = self.observe(&links);
        self.require_hashes(&links, &hashes)?;
        links.files.sort();
        links.files.dedup();
        Ok(Evidence { links, hashes })
    }

    fn require_hashes(&mut self, links: &Links, live: &Hashes) -> Result<()> {
        // Check explicit links in request order. A missing folder can overwrite the
        // same path in the merged hashes even when the file itself was readable.
        for (index, path) in links.files.iter().enumerate() {
            if !matches!(self.seen.get(path), Some(Ok(Some(_)))) {
                return Err(self.failure(path, file_field(index), tracked::missing()).into());
            }
        }
        if let Some((path, _)) = live.iter().find(|(_, hash)| hash.is_empty()) {
            let member = tracked::members(&self.folders, path)
                .find(|file| self.seen.get(*file).is_some_and(Result::is_err))
                .cloned();
            return Err(self
                .failure(member.as_ref().unwrap_or(path), "folders", Rejection::MissingFolder)
                .into());
        }
        Ok(())
    }

    fn failure(
        &mut self,
        path: &str,
        field: impl Into<String>,
        missing: impl Into<Error>,
    ) -> Error {
        if let Some(Err(error)) = self.seen.remove(path) {
            return Error::from(error).at(field);
        }
        missing.into().at(field).with("path", path)
    }
}
