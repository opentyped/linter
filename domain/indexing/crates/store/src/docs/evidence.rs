use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use source::PackageFiles;
use std::{collections::BTreeMap, path::Path};

use super::files::{self, Hashes};

#[derive(Serialize, Deserialize)]
pub(super) struct Evidence {
    pub(super) files: Vec<String>,
    pub(super) package: Option<String>,
    pub(super) hashes: Hashes,
}

impl Evidence {
    // Early documents stored only the explicit path-to-hash map.
    pub(super) fn decode(json: &str) -> Result<Self> {
        if let Ok(evidence) = serde_json::from_str(json) {
            return Ok(evidence);
        }
        let hashes: Hashes = serde_json::from_str(json)?;
        Ok(Self { files: hashes.keys().cloned().collect(), package: None, hashes })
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
    seen: BTreeMap<String, Option<String>>,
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
        for path in &evidence.files {
            live.insert(path.clone(), self.hash(path).unwrap_or_default());
        }
        if let Some(manifest) = &evidence.package {
            self.package(&mut live, manifest);
        }
        live
    }

    fn hash(&mut self, path: &str) -> Option<String> {
        self.seen.entry(path.to_owned()).or_insert_with(|| files::observed(self.root, path)).clone()
    }

    fn package(&mut self, live: &mut Hashes, manifest: &str) {
        let Some(members) = self.packages.members(manifest) else {
            live.insert(manifest.to_owned(), String::new());
            return;
        };
        for path in members {
            let hash =
                self.seen.entry(path.clone()).or_insert_with(|| files::observed(self.root, path));
            if let Some(hash) = hash {
                live.insert(path.clone(), hash.clone());
            }
        }
        live.entry(manifest.to_owned()).or_default();
    }

    pub(super) fn capture(
        &mut self,
        files: Vec<String>,
        package: Option<String>,
    ) -> Result<Evidence> {
        let mut evidence = Evidence { files, package, hashes: Hashes::new() };
        let live = self.observe(&evidence);
        for (path, hash) in &live {
            ensure!(!hash.is_empty(), "cannot track missing or unsafe file or package {path}");
        }
        evidence.hashes = live;
        Ok(evidence)
    }
}
