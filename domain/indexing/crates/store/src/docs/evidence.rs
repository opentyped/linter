use anyhow::Result;
use error::Error;
use serde::{Deserialize, Serialize};
use source::PackageFiles;
use std::{collections::BTreeMap, path::Path};

use super::{
    files::{self, Hashes},
    rejection::Rejection,
};

#[derive(Clone, Debug, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = DocumentLinks)]
pub(super) struct Links {
    pub(super) files: Vec<String>,
    #[schema(required)]
    pub(super) package: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub(super) struct Evidence {
    #[serde(flatten)]
    pub(super) links: Links,
    pub(super) hashes: Hashes,
}

impl Evidence {
    // Early documents stored only the explicit path-to-hash map.
    pub(super) fn decode(json: &str) -> Result<Self> {
        if let Ok(evidence) = serde_json::from_str(json) {
            return Ok(evidence);
        }
        let hashes: Hashes = serde_json::from_str(json)?;
        Ok(Self { links: Links { files: hashes.keys().cloned().collect(), package: None }, hashes })
    }

    pub(super) fn matches(&self, live: &Hashes, path: Option<&str>, stale: Option<bool>) -> bool {
        path.is_none_or(|p| self.hashes.contains_key(p) || live.contains_key(p))
            && stale.is_none_or(|wanted| wanted == (*live != self.hashes))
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
    packages: PackageFiles,
    seen: BTreeMap<String, Result<Option<String>>>,
}

impl<'a> Sources<'a> {
    pub(super) fn new(root: &'a Path, discover: bool) -> Result<Self> {
        let packages =
            if discover { PackageFiles::discover(root)? } else { PackageFiles::default() };
        Ok(Self { root, packages, seen: BTreeMap::new() })
    }

    pub(super) fn manifests(&self) -> Vec<String> {
        self.packages.manifests()
    }

    pub(super) fn observe(&mut self, evidence: &Evidence) -> Hashes {
        let mut live = Hashes::new();
        for path in &evidence.links.files {
            live.insert(
                path.clone(),
                Self::hash(self.root, &mut self.seen, path).unwrap_or_default(),
            );
        }
        if let Some(manifest) = &evidence.links.package {
            self.package(&mut live, manifest);
        }
        live
    }

    // Reads mark unreadable evidence stale. Keep the cause for a subsequent save.
    fn hash(
        root: &Path,
        seen: &mut BTreeMap<String, Result<Option<String>>>,
        path: &str,
    ) -> Option<String> {
        match seen.entry(path.to_owned()).or_insert_with(|| files::observed(root, path)) {
            Ok(hash) => hash.clone(),
            Err(_) => Some(String::new()),
        }
    }

    fn package(&mut self, live: &mut Hashes, manifest: &str) {
        let Some(members) = self.packages.members(manifest) else {
            live.insert(manifest.to_owned(), String::new());
            return;
        };
        for path in members.iter().filter(|path| !crate::local::is_internal(Path::new(path))) {
            if let Some(hash) = Self::hash(self.root, &mut self.seen, path) {
                live.insert(path.clone(), hash);
            }
        }
        live.entry(manifest.to_owned()).or_default();
    }

    pub(super) fn capture(
        &mut self,
        files: Vec<String>,
        package: Option<String>,
    ) -> Result<Evidence> {
        let mut evidence = Evidence { links: Links { files, package }, hashes: Hashes::new() };
        let live = self.observe(&evidence);
        self.require_hashes(&evidence.links, &live)?;
        evidence.links.files.sort();
        evidence.links.files.dedup();
        evidence.hashes = live;
        Ok(evidence)
    }

    fn require_hashes(&mut self, links: &Links, live: &Hashes) -> Result<()> {
        // Check explicit links in request order. A missing package can overwrite the
        // same path in the merged hashes even when the file itself was readable.
        for (index, path) in links.files.iter().enumerate() {
            if !matches!(self.seen.get(path), Some(Ok(Some(_)))) {
                return Err(self.failure(path, files::field(index), Rejection::MissingFile).into());
            }
        }
        if let Some((path, _)) = live.iter().find(|(_, hash)| hash.is_empty()) {
            return Err(self.failure(path, "package", Rejection::MissingPackage).into());
        }
        Ok(())
    }

    fn failure(&mut self, path: &str, field: impl Into<String>, missing: Rejection) -> Error {
        if let Some(Err(error)) = self.seen.remove(path) {
            return files::at(error, field);
        }
        files::at(missing, field).with("path", path)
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
            links: super::Links { files: files.clone(), package: None },
            hashes: Hashes::new(),
        };
        assert_eq!(sources.observe(&evidence)["a"], "");
        let error = sources.capture(files, None).err().context("unreadable evidence saved")?;
        let failure = Failure::from(error);
        assert_eq!(failure.kind, Kind::PermissionDenied);
        assert_eq!(failure.message, "denied");
        Ok(())
    }
}
