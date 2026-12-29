use serde::Serialize;
use utoipa::ToSchema;

use crate::finding::Finding;

/// All that a lint of the repository says.
#[derive(Clone, Debug, Default, Serialize, ToSchema)]
pub struct Report {
    /// What has to be fixed.
    pub findings: Vec<Finding>,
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
        let about = |found: &Finding| paths.iter().any(|path| found.concerns(path));
        self.findings.retain(about);
        self.excepted.retain(about);
    }
}
