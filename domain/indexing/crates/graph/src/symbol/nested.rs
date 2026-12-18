//! Declarations by the file they are in and the names around them.

use std::collections::HashMap;

use lang::Kind;

use crate::file::Files;

/// What each file declares, by its name and the names around it.
pub(crate) struct NestedMap<'a>(HashMap<(u32, Vec<&'a str>), u32>);

impl<'a> NestedMap<'a> {
    /// Every node by its file, its name and those around it. What is in an `impl` is in its
    /// type, and so is a method written outside it.
    pub(crate) fn new(files: Files<'a>) -> Self {
        let mut declared = HashMap::new();
        for node in files.nodes.iter().filter(|node| !matches!(node.kind, Kind::Impl | Kind::File))
        {
            let mut names = files.names_of(node);
            if let (1, Some(of)) = (names.len(), &node.signature.of) {
                names.insert(0, of);
            }
            declared.entry((node.file, names)).or_insert(node.id);
        }
        Self(declared)
    }

    /// What the file `file` declares by `names`, the outermost first.
    pub(crate) fn get(&self, file: u32, names: &[&'a str]) -> Option<u32> {
        self.0.get(&(file, names.to_vec())).copied()
    }
}
