//! Where a path leads among modules.

use lang::DeclarationId;
use std::borrow::Cow;

use crate::{file::Files, symbol::NestedMap};

/// Where a path leads: the files of one module, and the names left over inside them.
#[derive(Debug)]
pub(crate) struct Place<'a> {
    pub(crate) files: Cow<'a, [u32]>,
    pub(crate) rest: Vec<String>,
}

impl Place<'_> {
    /// Its file: `own`, when that is among them.
    pub(crate) fn file(&self, own: u32) -> u32 {
        if self.files.contains(&own) { own } else { self.files[0] }
    }

    /// The declaration its files have by the longest start of the names left over, as `nested`
    /// has them, what `files` export by another name undone.
    pub(crate) fn declared(&self, files: Files, nested: &NestedMap) -> Option<DeclarationId> {
        self.files.iter().find_map(|file| {
            let rest = files.declared_as(*file, &self.rest);
            let names: Vec<&str> = rest.iter().map(String::as_str).collect();
            let mut used = (1..=names.len()).rev();
            used.find_map(|used| nested.get(*file, &names[..used]))
        })
    }
}
