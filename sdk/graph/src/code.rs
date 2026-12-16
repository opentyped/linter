//! All the code there is, and what is declared and given in it.

use std::collections::HashMap;

use lang::{Binding, Names};

use crate::{Graph, declarations::Declarations, symbols::Symbols};

/// The code, and what its names are given by.
pub(crate) struct Code<'a> {
    pub(crate) graph: &'a Graph,
    /// By file.
    pub(crate) names: &'a [Names],
    pub(crate) declarations: Declarations<'a>,
    /// The imports that give a name at a node.
    pub(crate) given: HashMap<(u32, &'a str), Vec<&'a Binding>>,
    pub(crate) symbols: Symbols<'a>,
}

impl Code<'_> {
    /// The file `node` is in.
    pub(crate) fn file(&self, node: u32) -> u32 {
        self.graph.nodes[node as usize].file
    }

    /// `rest`, what is named in the file at `at`, by the names used in there: what it exports by
    /// another.
    pub(crate) fn inside(&self, at: u32, rest: &[String]) -> Vec<String> {
        let exports = &self.names[at as usize].exports;
        let own = rest.first().and_then(|first| exports.get(first));
        own.into_iter().chain(&rest[usize::from(own.is_some())..]).cloned().collect()
    }
}
