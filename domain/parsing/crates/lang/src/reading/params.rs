//! What a file writes of the types its parameters take.

use std::collections::HashMap;

use tree_sitter::Node;

use super::Source;
use crate::{
    Param, Shape, Span, WrittenType,
    language::{Capture, Match, Matches},
};

/// What a file writes of the types of its parameters: the one type each is of, and the literals
/// that may be types in words.
pub(crate) struct ParamTypes {
    /// The one type each parameter is of, by its name, by the parameter's id.
    of: HashMap<usize, String>,
    /// The bytes of each literal.
    literals: Vec<Span>,
}

impl ParamTypes {
    /// Those `matches` capture, in `source`.
    pub(crate) fn of(source: Source, matches: &Matches) -> Self {
        let one_of = |one: &Match| {
            Some((one.get(Capture::Param)?.id(), source.line(one.get(Capture::ParamOf)?)))
        };
        let literals = matches.captured(Capture::Shape(Shape::Literal));
        let literals = literals.map(|(_, literal)| literal.byte_range().into());
        Self { of: matches.into_iter().filter_map(one_of).collect(), literals: literals.collect() }
    }

    /// The parameter `one` captures as `node`, in `source`.
    pub(crate) fn param(&self, source: Source, one: &Match, node: Node) -> Option<Param> {
        let name = source.line(one.get(Capture::Name)?);
        let written = one.get(Capture::Type).map(|kind| WrittenType {
            text: source.line(kind),
            span: self.plain(kind.byte_range().into()),
        });
        Some(Param { name, written, of: self.of.get(&node.id()).cloned() })
    }

    /// `span`, where no literal is in it: then it may be a type in words.
    fn plain(&self, span: Span) -> Option<Span> {
        (!self.literals.iter().any(|literal| span.contains(*literal))).then_some(span)
    }
}
