//! Functions that are written in parts: `def f(0)`, then `def f(n)`.

use std::collections::HashMap;

use crate::{Kind, reader::Reader, typed::Placed};

impl Reader<'_> {
    /// Makes one node of functions that are parts of one; of what is `placed`, what is left.
    pub(crate) fn join<'m, 't>(&mut self, placed: Vec<Placed<'m, 't>>) -> Vec<Placed<'m, 't>> {
        // Which node each is in the end, by what it was.
        let mut into: Vec<u32> = Vec::with_capacity(self.nodes.len());
        let mut last: HashMap<u32, u32> = HashMap::new();
        let (mut nodes, mut bytes) = (Vec::new(), Vec::new());
        let of = std::mem::take(&mut self.bytes);
        for (mut node, of) in std::mem::take(&mut self.nodes).into_iter().zip(of) {
            node.parent = node.parent.map(|parent| into[parent as usize]);
            let before = node.parent.and_then(|parent| last.get(&parent)).copied();
            let before = before.filter(|before| {
                let one: &crate::Node = &nodes[*before as usize];
                let called = matches!(node.kind, Kind::Function | Kind::Method | Kind::Macro);
                let takes = node.signature.params.len() == one.signature.params.len();
                called && takes && one.kind == node.kind && one.name == node.name
            });
            if let Some(before) = before {
                let one: &mut crate::Node = &mut nodes[before as usize];
                one.span.last = node.span.last;
                one.signature.attributes.append(&mut node.signature.attributes);
                let bytes: &mut std::ops::Range<usize> = &mut bytes[before as usize];
                bytes.end = of.end;
                into.push(before);
                continue;
            }
            node.id = nodes.len() as u32;
            last.extend(node.parent.map(|parent| (parent, node.id)));
            into.push(node.id);
            nodes.push(node);
            bytes.push(of);
        }
        (self.nodes, self.bytes) = (nodes, bytes);
        let index = std::mem::take(&mut self.index).into_iter();
        self.index = index.map(|(syntax, node)| (syntax, into[node as usize])).collect();
        // What a part after the first calls its parameters is for itself.
        let mut first = std::collections::HashSet::new();
        let placed = placed
            .into_iter()
            .map(|(node, at, one, syntax)| (into[node as usize], at, one, syntax));
        placed.filter(|(node, at, ..)| first.insert((*node, *at))).collect()
    }
}
