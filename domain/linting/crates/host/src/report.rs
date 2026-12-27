use relative_path::RelativePath;
use serde::Serialize;
use spec::Spec;
use utoipa::ToSchema;

use crate::finding::Finding;

/// All that a lint of the repository says.
#[derive(Debug, Default, Serialize, ToSchema)]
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
            let path = RelativePath::new(relative(&found.path));
            let near = |asked: &&str| {
                path.starts_with(asked) || RelativePath::new(asked).starts_with(path)
            };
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

/// `path` from the root: the root itself, which is asked as `.`, is empty.
fn relative(path: &str) -> &str {
    if path == "." { "" } else { path }
}
