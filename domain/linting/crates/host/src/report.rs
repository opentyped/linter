mod comment;
pub(crate) mod comments;
pub(crate) mod excepts;
pub(crate) mod fault;
pub(crate) mod finding;
pub(crate) mod line;

use serde::Serialize;
use spec::Spec;
use ts_rs::TS;
use word::path::within;

use self::finding::Finding;

/// All that a lint of the repository says.
#[derive(Debug, Default, Serialize, TS)]
pub struct Report {
    /// What has to be fixed.
    pub findings: Vec<Finding>,
    /// What is wrong, and was accepted: see `arch.accepted`.
    #[serde(rename = "known")]
    pub accepted: Vec<Finding>,
    /// What the spec or a comment lets stand.
    pub excepted: Vec<Finding>,
    /// The rules that were not asked, as they run programs: whatever they find is not here.
    pub unasked: Vec<String>,
}

impl Report {
    /// Leaves what is about one of `paths`, files or directories: in it, or said of a directory
    /// it is in or of the spec. All of it when there is none.
    pub fn narrow(&mut self, paths: &[String]) {
        if paths.is_empty() {
            return;
        }
        let asked: Vec<&str> = paths.iter().map(|path| relative(path)).collect();
        let about = |found: &Finding| {
            let path = relative(&found.path);
            let near = |asked: &&str| within(asked, path) || within(path, asked);
            found.path == Spec::FILE || asked.iter().any(near)
        };
        for found in [&mut self.findings, &mut self.accepted, &mut self.excepted] {
            found.retain(about);
        }
    }

    /// Everything that is wrong, accepted or not: not what the spec or a comment lets stand.
    pub fn all(&self) -> impl Iterator<Item = &Finding> {
        self.findings.iter().chain(&self.accepted)
    }
}

/// `path` as `within` takes it: the root, which is asked as `.`, is empty.
fn relative(path: &str) -> &str {
    if path == "." { "" } else { path }
}
