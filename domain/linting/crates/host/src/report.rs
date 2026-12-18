use serde::Serialize;
use spec::Spec;
use ts_rs::TS;
use word::path::within;

use crate::finding::Finding;

/// All that a check of the repository says.
#[derive(Debug, Default, Serialize, TS)]
pub struct Report {
    /// What has to be fixed, by path.
    #[serde(rename = "findings")]
    pub to_fix: Vec<Finding>,
    /// What is wrong, and was accepted: see `arch.accepted`.
    #[serde(rename = "known")]
    pub accepted: Vec<Finding>,
    /// What the spec or a comment lets stand.
    #[serde(rename = "excepted")]
    pub let_stand: Vec<Finding>,
    /// The rules that were not asked, as they run programs: whatever they find is not here.
    #[serde(rename = "unasked")]
    pub not_asked: Vec<String>,
}

impl Report {
    /// Leaves what is about one of `paths`, files or directories: in it, or said of a directory
    /// it is in or of the spec. All of it when there is none.
    pub fn narrow(&mut self, paths: &[String]) {
        if paths.is_empty() {
            return;
        }
        let asked: Vec<&str> = paths.iter().map(|path| root(path)).collect();
        let about = |found: &Finding| {
            let path = root(&found.path);
            let near = |asked: &&str| within(asked, path) || within(path, asked);
            found.path == Spec::FILE || asked.iter().any(near)
        };
        for found in [&mut self.to_fix, &mut self.accepted, &mut self.let_stand] {
            found.retain(about);
        }
    }

    /// Everything that is wrong, accepted or not.
    pub fn all(&self) -> impl Iterator<Item = &Finding> {
        self.to_fix.iter().chain(&self.accepted)
    }
}

/// `path` as `within` takes it: the root, which is asked as `.`, is empty.
fn root(path: &str) -> &str {
    if path == "." { "" } else { path }
}
