//! Explicit calls across processes, resolved against the same snapshot as imports.
use graph::{File, FileId};

use crate::{Finding, Repository};

/// File endpoints of one `connect` declaration.
pub struct Call<'a> {
    /// Caller in the current graph.
    pub from: FileId,
    /// Receiver in the current graph.
    pub to: FileId,
    /// Transport, paths and source line in the spec.
    pub declaration: &'a spec::Connection,
}

/// Runtime calls and the declarations that could not be resolved.
#[derive(Default)]
pub struct Connections<'a> {
    /// Declarations with two indexed non-test source files.
    pub calls: Vec<Call<'a>>,
    pub(crate) findings: Vec<Finding>,
}

impl<'a> Connections<'a> {
    /// Resolve declared calls without adding imports to the source graph.
    #[must_use]
    pub fn resolve(repo: &'a Repository) -> Self {
        let mut result = Self::default();
        for declaration in repo.spec.connections() {
            let from = result.endpoint(&repo.graph.files, &declaration.from, declaration.line);
            let to = result.endpoint(&repo.graph.files, &declaration.to, declaration.line);
            if let (Some(from), Some(to)) = (from, to) {
                result.calls.push(Call { from, to, declaration });
            }
        }
        result
    }

    fn endpoint(&mut self, files: &[File], path: &str, line: spec::Line) -> Option<FileId> {
        if let Some(id) = FileId::find(files, path)
            && files[id.index()].has_code()
            && !files[id.index()].test
        {
            return Some(id);
        }
        let message = format!("`connect` endpoint `{path}` is not an indexed non-test source file");
        let finding =
            Finding { rule: "connect".into(), firm: true, ..Finding::of_spec(line, message) };
        self.findings.push(finding.hint(
            "Update the path or language coverage, or remove the call if it no longer exists.",
        ));
        None
    }
}
