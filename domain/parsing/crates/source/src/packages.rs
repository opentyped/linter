//! Package boundaries for change tracking. A manifest owns the Git-visible files
//! below it until a nearer manifest takes over, including files without a parser.
use std::{collections::BTreeMap, path::Path, sync::LazyLock};

use anyhow::{Context as _, Result};
use globset::{Glob, GlobSet, GlobSetBuilder};

use crate::{Repository, languages};

static MANIFESTS: LazyLock<Result<GlobSet>> = LazyLock::new(manifest_patterns);

fn manifest_patterns() -> Result<GlobSet> {
    let mut patterns = GlobSetBuilder::new();
    for (_, definition) in languages::definitions()? {
        if let Some(pattern) = definition.package.and_then(|p| p.manifest) {
            patterns.add(Glob::new(&pattern)?);
        }
    }
    Ok(patterns.build()?)
}

/// A stable manifest path identifies a package, even if another has the same name.
#[derive(Default)]
pub struct PackageFiles {
    files: BTreeMap<String, Vec<String>>,
}

impl PackageFiles {
    /// Collect files by nearest package, without loading grammars or executing manifests.
    ///
    /// # Errors
    /// When the Git working tree or a built-in manifest pattern cannot be read.
    pub fn discover(root: &Path) -> Result<Self> {
        let repository = match Repository::open(root) {
            Ok(repo) => repo,
            Err(_) if !root.join(".git").try_exists()? => return Ok(Self::default()),
            Err(error) => return Err(error),
        };
        let entries = repository.entries(root)?;
        let files = entries.all.iter().filter_map(crate::Entry::file);
        let patterns = MANIFESTS.as_ref().map_err(|e| anyhow::anyhow!("{e}"))?;
        let mut owners = BTreeMap::<&str, Vec<&str>>::new();
        for file in files.clone() {
            let name = Path::new(file).file_name().context("empty file name")?;
            if patterns.is_match(name) {
                owners.entry(path::directory(file)).or_default().push(file);
            }
        }
        Ok(Self::collect(files, &owners))
    }

    fn collect<'a>(
        files: impl Iterator<Item = &'a str>,
        owners: &BTreeMap<&str, Vec<&str>>,
    ) -> Self {
        let mut grouped = Self::default();
        for file in files {
            let mut dirs = Path::new(file).ancestors().skip(1).filter_map(Path::to_str);
            if let Some(packages) = dirs.find_map(|dir| owners.get(dir)) {
                for package in packages {
                    grouped.files.entry((*package).to_owned()).or_default().push(file.to_owned());
                }
            }
        }
        grouped
    }

    /// Manifest paths available for an explicit package link.
    #[must_use]
    pub fn manifests(&self) -> Vec<String> {
        self.files.keys().cloned().collect()
    }

    /// Current members, including the manifest. A missing package has no membership.
    #[must_use]
    pub fn members(&self, manifest: &str) -> Option<&[String]> {
        self.files.get(manifest).map(Vec::as_slice)
    }
}
