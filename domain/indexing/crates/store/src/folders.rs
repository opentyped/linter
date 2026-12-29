//! Git-visible directory membership shared by document links and annotations.
use anyhow::Result;
use source::{Entry, Repository};
use std::{collections::BTreeSet, path::Path};

pub(super) fn validate(path: &str) -> Result<()> {
    if path == "." {
        return Ok(());
    }
    crate::tracked::validate(path)
}

#[derive(Default)]
pub(super) struct Folders {
    paths: BTreeSet<String>,
}

impl Folders {
    pub(super) fn from_files(paths: impl IntoIterator<Item = String>) -> Self {
        Self {
            paths: paths
                .into_iter()
                .filter(|path| !crate::local::is_internal(Path::new(path)))
                .collect(),
        }
    }

    pub(super) fn contains(&self, path: &str) -> bool {
        self.paths.contains(path)
    }

    pub(super) fn discover(root: &Path) -> Result<Self> {
        let repository = match Repository::open(root) {
            Ok(repo) => repo,
            Err(_) if !root.join(".git").try_exists()? => return Ok(Self::default()),
            Err(error) => return Err(error),
        };
        let entries = repository.entries(root)?;
        Ok(Self::from_files(entries.all.iter().filter_map(Entry::file).map(str::to_owned)))
    }

    pub(super) fn folders(&self) -> Vec<String> {
        let mut names = BTreeSet::new();
        if !self.paths.is_empty() {
            names.insert(".");
        }
        for path in &self.paths {
            for parent in Path::new(path).ancestors().skip(1).filter_map(Path::to_str) {
                if parent.is_empty() || !names.insert(parent) {
                    break;
                }
            }
        }
        names.into_iter().map(str::to_owned).collect()
    }

    pub(super) fn members(&self, folder: &str) -> impl Iterator<Item = &String> {
        let prefix = if folder == "." { String::new() } else { format!("{folder}/") };
        self.paths.range(prefix.clone()..).take_while(move |path| path.starts_with(&prefix))
    }
}
