//! The types declarations are said to be of: what a function takes and makes.

use std::{collections::HashMap, ops::Range};

use tree_sitter::Node as Piece;

use crate::{Shape, language::Role, outline::Match, reader::Reader};

/// The types a file's declarations are said to be of, not looked up yet.
#[derive(Default)]
pub struct Types {
    /// Each that is one type by its name.
    pub named: Vec<Typed>,
    /// Where the whole type of a parameter is written: the node, which of its parameters, the
    /// bytes.
    pub params: Vec<(u32, usize, Range<usize>)>,
}

/// A type a node's declaration names.
pub struct Typed {
    /// The node.
    pub node: u32,
    /// Which part of it.
    pub part: Part,
    /// The type, as written.
    pub name: String,
}

/// Which part of a declaration has a type.
#[derive(Clone, Copy)]
pub enum Part {
    /// This one of its parameters.
    Param(usize),
    /// What it returns.
    Returns,
}

/// A parameter of a node: which one, and the match and syntax that say so.
pub(crate) type Placed<'m, 't> = (u32, usize, &'m Match<'t>, Piece<'t>);

impl Types {
    /// The types `matches` say declarations are of, `placed` the parameters among them.
    pub(crate) fn read(reader: &Reader, matches: &[Match], placed: &[Placed]) -> Self {
        let one_of = |one: &Match| {
            Some((one.get(Role::Param)?.id(), reader.source.line(one.get(Role::ParamOf)?)))
        };
        let of: HashMap<usize, String> = matches.iter().filter_map(one_of).collect();
        let literals: Vec<Range<usize>> = matches
            .iter()
            .filter_map(|one| Some(one.get(Role::Shapes(Shape::Literal))?.byte_range()))
            .collect();
        // A type with text in it may be one in words: `"Wallet"`.
        let plain = |bytes: &Range<usize>| {
            !literals.iter().any(|it| bytes.start <= it.start && it.end <= bytes.end)
        };
        let returned = matches.iter().filter_map(|one| one.get(Role::ReturnsOf));
        let returned = returned.map(|name| Typed {
            node: reader.around(name),
            part: Part::Returns,
            name: reader.source.line(name),
        });
        let taken = placed.iter().filter_map(|(node, at, _, syntax)| {
            let name = of.get(&syntax.id())?.clone();
            Some(Typed { node: *node, part: Part::Param(*at), name })
        });
        let params = placed.iter().filter_map(|(node, at, one, _)| {
            let bytes = one.get(Role::Type)?.byte_range();
            Some((*node, *at, bytes)).filter(|(.., bytes)| plain(bytes))
        });
        Self { named: returned.chain(taken).collect(), params: params.collect() }
    }

    /// The same, when the file's first node is `first` rather than 0.
    #[must_use]
    pub fn after(mut self, first: u32) -> Self {
        self.named.iter_mut().for_each(|typed| typed.node += first);
        self.params.iter_mut().for_each(|(node, ..)| *node += first);
        self
    }
}
