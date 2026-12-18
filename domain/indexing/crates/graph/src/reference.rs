//! A place that names something, and where that leads.

use lang::DeclarationId;

use crate::{Name, Origin, Target, file::Files, resolve::Resolution};

/// One place naming something.
#[derive(Clone, Debug)]
pub struct Reference {
    /// The innermost declaration it is in.
    pub from: DeclarationId,
    /// Its line, from 1.
    pub line: u32,
    /// What is named, an imported alias replaced by its import.
    pub name: Name,
    /// What that is outside the project, when a file of it only passes it on: one of these.
    pub origins: Vec<Origin>,
    /// Where that is.
    pub target: Target,
    /// The declaration named, when it is known.
    pub to: Option<DeclarationId>,
    /// Whether it is test code.
    pub test: bool,
    /// Whether an import says it.
    pub imported: bool,
}

impl Reference {
    /// One in the declaration `from`, on `line`, that names `name`, which leads to `lead` among
    /// `files`; neither test code nor an import yet.
    pub(crate) fn new(
        from: DeclarationId,
        line: u32,
        name: Name,
        lead: Resolution,
        files: Files,
    ) -> Self {
        let (target, to, origins) = lead.split(files);
        Self { from, line, name, origins, target, to, test: false, imported: false }
    }
}
