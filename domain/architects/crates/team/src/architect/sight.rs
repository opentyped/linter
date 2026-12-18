use std::path;

use crate::{Path, Subject, Template};

/// How an architect sees the code.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Sight<'a> {
    /// With every tool of the MCP server, the root as their directory.
    Tools,
    /// Only these files, and no tool.
    Files(&'a [Template]),
}

impl Sight<'_> {
    /// What it is told of how it sees the code of `subject`, in the repository at `root`.
    pub(crate) fn describe(&self, subject: &Subject, root: &path::Path) -> String {
        let root = root.display();
        match self {
            Self::Tools => format!(
                "The repository is at `{root}`: give that as `directory` to each tool. You work with the tools of \
                 the MCP server `linter`, all of them. Read the code with them, and with nothing else: they know \
                 what is declared where, what uses what, and what the spec says."
            ),
            Self::Files(reads) => {
                let reads: Vec<String> =
                    reads.iter().map(|it| format!("`{}`", it.render(subject))).collect();
                format!(
                    "You do not look at the code: what you make is to follow from what is asked, and not from what \
                     there is. Of the repository at `{root}` you read {}, and nothing else; you use no tool of the MCP \
                     server `linter`, and no other way to see the code.",
                    reads.join(", ")
                )
            }
        }
    }

    /// What it is told of its subject, the directory at `path`: one that sees the code may look around it.
    pub(crate) fn subject(&self, path: &Path) -> String {
        let around = match self {
            Self::Tools => " Look anywhere else that helps you understand it.",
            Self::Files(_) => "",
        };
        format!("Your subject is what is in `{path}`: judge that.{around}")
    }
}
