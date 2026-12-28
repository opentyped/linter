//! Compare only the selected lines. The full file digest guards what the editor saw.
use super::input::Draft;
use crate::database::START_LINE;
use crate::tracked;
use anyhow::{Context as _, Result, ensure};
use error::Error;
use hash::Sha256;
use source::{Builtins, Repository};
use std::{collections::HashSet, path::Path};

pub(super) struct SourceTree<'a> {
    root: &'a Path,
    eligible: HashSet<String>,
}

impl<'a> SourceTree<'a> {
    pub(super) fn new(root: &'a Path) -> Result<Self> {
        let entries = Repository::open(root)?.entries(root)?;
        let selected = Builtins::selection(&entries.all, root)?;
        Ok(Self { root, eligible: selected.read.into_iter().collect() })
    }

    pub(super) fn load(&self, path: &str) -> Result<String> {
        ensure!(
            self.eligible.contains(path),
            Error::not_found("file is missing, ignored or outside the source tree")
                .field("path", path)
        );
        let bytes = tracked::read(self.root, path)?;
        ensure!(
            bytes.len() <= 2 * 1024 * 1024 && !bytes.contains(&0),
            Error::failed_precondition("expected a source file up to 2 MiB")
        );
        String::from_utf8(bytes).context(Error::failed_precondition("expected UTF-8 source"))
    }
}

pub(super) struct Source<'a> {
    contents: &'a str,
    lines: Vec<&'a str>,
}

impl<'a> Source<'a> {
    pub(super) fn new(contents: &'a str) -> Self {
        Self { contents, lines: contents.lines().collect() }
    }

    pub(super) fn digest(&self, first: u32, last: u32) -> Option<String> {
        let lines = self.lines.get(first.checked_sub(1)? as usize..last as usize)?;
        Some(Sha256::of_parts(lines.iter().map(|line| line.as_bytes())).to_string())
    }

    pub(super) fn review(&self, input: &Draft, changed: bool) -> Result<String> {
        if let Some(expected) = &input.source_revision {
            ensure!(
                *expected == Sha256::of(self.contents.as_bytes()).to_string(),
                Error::aborted("source changed since it was read").with_reason("stale_source")
            );
        } else {
            ensure!(
                !changed,
                Error::failed_precondition(
                    "review the current selection with code_expand or stopslop --json search show and supply source_revision"
                )
                .with_reason("missing_source_revision")
            );
        }
        self.digest(input.start_line, input.last()).with_context(|| {
            let field =
                if input.start_line as usize > self.lines.len() { START_LINE } else { "end_line" };
            Error::invalid_argument("selection extends past the file")
                .field(field, "line does not exist")
        })
    }
}
