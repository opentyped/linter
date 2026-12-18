//! Where a path leads among modules.

use std::borrow::Cow;

use crate::symbol::Table;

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

    /// The declaration of `table` its files have by the longest start of the names left over,
    /// what they export by another name undone.
    pub(crate) fn declared(&self, table: &Table) -> Option<u32> {
        self.files.iter().find_map(|file| {
            let rest = table.inside(*file, &self.rest);
            let names: Vec<&str> = rest.iter().map(String::as_str).collect();
            let mut used = (1..=names.len()).rev();
            used.find_map(|used| table.nested.get(*file, &names[..used]))
        })
    }
}
