//! Git-visible directory membership shared by document links and annotations.
use anyhow::{Result, ensure};
use error::{Error, Kind};
use source::{Entry, Repository};
use std::{collections::BTreeSet, path::Path};

pub(super) fn validate(path: &str) -> Result<()> {
    if path == "." {
        return Ok(());
    }
    validate_file(path)
}

pub(crate) fn validate_file(path: &str) -> Result<()> {
    ensure!(
        path.len() <= 4096
            && !path.contains(['\\', ':'])
            && !path.chars().any(char::is_control)
            && path.split('/').all(valid_component),
        Kind::InvalidArgument.message("expected a repository-relative path")
    );
    ensure!(
        !crate::local::is_internal(Path::new(path)),
        Error::invalid_argument("cannot track local stopslop state").with_reason("internal_file")
    );
    ensure!(!database(path), Kind::InvalidArgument.message("cannot track a database"));
    Ok(())
}

fn valid_component(part: &str) -> bool {
    !part.is_empty() && !part.ends_with(['.', ' ']) && !part.eq_ignore_ascii_case(".git")
}

fn database(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    [".db", ".sqlite", ".sqlite3"].iter().any(|suffix| lower.ends_with(suffix))
}

#[derive(Default)]
pub(super) struct Folders {
    paths: BTreeSet<String>,
    // Missing files still match document lookups but never enter directory digests.
    deleted: BTreeSet<String>,
}

impl Folders {
    pub(super) fn from_files(paths: impl IntoIterator<Item = String>) -> Self {
        Self {
            paths: paths
                .into_iter()
                .filter(|path| !crate::local::is_internal(Path::new(path)))
                .collect(),
            deleted: BTreeSet::new(),
        }
    }

    pub(super) fn contains(&self, path: &str) -> bool {
        self.paths.contains(path)
    }

    pub(super) fn listed(&self, path: &str) -> bool {
        self.contains(path) || self.deleted.contains(path)
    }

    pub(super) fn discover(root: &Path) -> Result<Self> {
        let repository = match Repository::open(root) {
            Ok(repo) => repo,
            Err(_) if !root.join(".git").try_exists()? => return Ok(Self::default()),
            Err(error) => return Err(error),
        };
        let mut deleted = BTreeSet::new();
        let entries = repository.entries_with_deletions(root, |path| {
            deleted.insert(path.to_owned());
        })?;
        let files = entries.all.iter().filter_map(Entry::file).map(str::to_owned);
        Ok(Self { deleted, ..Self::from_files(files) })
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
