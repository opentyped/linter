use super::folders::Folders;
use anyhow::{Result, ensure};
use error::Error;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::Path};

use super::{input::file_field, rejection::Rejection};
use crate::tracked;

pub(super) type Hashes = BTreeMap<String, String>;

#[derive(Clone, Debug, Serialize, utoipa::ToSchema)]
#[schema(as = DocumentLinks)]
pub(super) struct Links {
    pub(super) files: Vec<String>,
    pub(super) location: String,
    pub(super) folders: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, utoipa::ToSchema)]
#[schema(as = DocumentPreview)]
pub(super) struct DocPreview {
    pub(super) title: String,
    /// Whitespace-separated words in the Markdown source, including headings and code.
    words: usize,
}

impl DocPreview {
    pub(super) fn from_body(body: &str) -> Self {
        let first = body.trim().lines().next().unwrap_or_default();
        Self {
            title: first.strip_prefix("# ").unwrap_or(first).trim().to_owned(),
            words: body.split_whitespace().count(),
        }
    }
}

#[derive(Serialize)]
pub(super) struct Evidence {
    #[serde(flatten)]
    pub(super) links: Links,
    pub(super) hashes: Hashes,
    // Only the runner writes this field. A project may own a template named workflow.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) workflow: Option<DocPreview>,
}

#[derive(Deserialize)]
struct Stored {
    files: Vec<String>,
    location: Option<String>,
    #[serde(default)]
    folders: Vec<String>,
    folder: Option<String>,
    package: Option<String>,
    hashes: Hashes,
    workflow: Option<DocPreview>,
}

fn parent_folder(path: &str) -> String {
    path.rsplit_once('/').map_or(".", |(parent, _)| parent).to_owned()
}

impl Evidence {
    pub(super) fn workflow(body: &str) -> Result<Self> {
        ensure!(
            !body.trim().is_empty() && !body.contains('\0'),
            Error::invalid_argument("expected nonblank workflow Markdown without NUL").at("body")
        );
        let mut preview = DocPreview::from_body(body);
        preview.title.truncate(preview.title.floor_char_boundary(512));
        Ok(Self {
            links: Links { files: vec![], location: ".".into(), folders: vec![] },
            hashes: Hashes::new(),
            workflow: Some(preview),
        })
    }

    // Early documents stored only the explicit path-to-hash map.
    pub(super) fn decode(json: &str) -> Result<Self> {
        if let Ok(mut old) = serde_json::from_str::<Stored>(json) {
            // Keep the reviewed hashes so newly included nested files require review.
            let folder = old.folder.or_else(|| old.package.as_deref().map(parent_folder));
            let location = old.location.or_else(|| folder.clone()).unwrap_or_else(|| ".".into());
            old.folders.extend(folder);
            return Ok(Self {
                links: Links { files: old.files, location, folders: old.folders },
                hashes: old.hashes,
                workflow: old.workflow,
            });
        }
        let hashes: Hashes = serde_json::from_str(json)?;
        Ok(Self {
            links: Links {
                files: hashes.keys().cloned().collect(),
                location: ".".into(),
                folders: vec![],
            },
            hashes,
            workflow: None,
        })
    }

    pub(super) fn covers(&self, live: &Hashes, path: &str) -> bool {
        self.hashes.contains_key(path) || live.contains_key(path)
    }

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
}

impl<'a> Sources<'a> {
    pub(super) fn new(root: &'a Path, discover: bool) -> Result<Self> {
        let folders = if discover { Folders::discover(root)? } else { Folders::default() };
        Ok(Self { root, folders, seen: BTreeMap::new() })
    }

    pub(super) fn folders(&self) -> Vec<String> {
        self.folders.folders()
    }

    pub(super) fn observe(&mut self, evidence: &Evidence) -> Hashes {
        let mut live = Hashes::new();
        for path in &evidence.links.files {
            live.insert(
                path.clone(),
                Self::hash(self.root, &mut self.seen, path).unwrap_or_default(),
            );
        }
        for folder in &evidence.links.folders {
            self.folder(&mut live, folder);
        }
        live
    }

    // Reads mark unreadable evidence stale. Keep the cause for a subsequent save.
    fn hash(
        root: &Path,
        seen: &mut BTreeMap<String, Result<Option<String>>>,
        path: &str,
    ) -> Option<String> {
        match seen.entry(path.to_owned()).or_insert_with(|| tracked::observed(root, path)) {
            Ok(hash) => hash.clone(),
            Err(_) => Some(String::new()),
        }
    }

    fn folder(&mut self, live: &mut Hashes, folder: &str) {
        let mut found = false;
        for path in self.folders.members(folder) {
            if let Some(hash) = Self::hash(self.root, &mut self.seen, path) {
                live.insert(path.clone(), hash);
                found = true;
            }
        }
        if !found {
            live.insert(folder.to_owned(), String::new());
        }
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
        let mut evidence = Evidence {
            links: Links { files, location, folders },
            hashes: Hashes::new(),
            workflow: None,
        };
        let live = self.observe(&evidence);
        self.require_hashes(&evidence.links, &live)?;
        evidence.links.files.sort();
        evidence.links.files.dedup();
        evidence.hashes = live;
        Ok(evidence)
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
            return Err(self.failure(path, "folders", Rejection::MissingFolder).into());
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

#[cfg(test)]
mod tests {
    use super::{Evidence, Hashes, Path, Result, Sources};
    use anyhow::Context as _;
    use error::{Error as Failure, Kind};

    #[test]
    fn stale_observations_keep_the_save_failure() -> Result<()> {
        let mut sources = Sources::new(Path::new("."), false)?;
        let files = vec!["a".to_owned()];
        let error =
            anyhow::anyhow!("private cause").context(Kind::PermissionDenied.message("denied"));
        sources.seen.insert("a".into(), Err(error));
        let evidence = Evidence {
            links: super::Links { files: files.clone(), location: ".".into(), folders: vec![] },
            hashes: Hashes::new(),
            workflow: None,
        };
        assert_eq!(sources.observe(&evidence)["a"], "");
        let error = sources
            .capture(files, ".".into(), vec![])
            .err()
            .context("unreadable evidence saved")?;
        let failure = Failure::from(error);
        assert_eq!(failure.kind, Kind::PermissionDenied);
        assert_eq!(failure.message, "denied");
        Ok(())
    }
}
