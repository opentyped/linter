//! What a file writes of the types its parameters take.

use position::{Span, Spans};
use std::collections::HashMap;

use tree_sitter::Node;

use super::{Match, Matches};
use crate::{
    definition::Capture,
    text::Text,
    unit::{
        declaration::{Param, WrittenType},
        piece::Shape,
    },
};

/// What a file writes of the types of its parameters: the one type each is of, and the literals
/// that may be types in words.
pub(crate) struct ParamTypes {
    /// The one type each parameter is of, by its name, by the parameter's id.
    of: HashMap<usize, String>,
    /// The bytes of each literal.
    literals: Spans,
}

impl ParamTypes {
    /// Those `matches` capture, in `text`.
    pub(crate) fn of(text: Text, matches: &Matches) -> Self {
        let one_of = |one: &Match| {
            Some((one.get(Capture::Param)?.id(), text.flat(one.get(Capture::ParamOf)?)))
        };
        let literals = matches.spans(Capture::Shape(Shape::Literal));
        Self { of: matches.into_iter().filter_map(one_of).collect(), literals }
    }

    /// The parameter `one` captures as `node`, in `text`.
    pub(crate) fn param(&self, text: Text, one: &Match, node: Node) -> Option<Param> {
        let name = text.flat(one.get(Capture::Name)?);
        let written = one.get(Capture::Type).map(|kind| WrittenType {
            text: text.flat(kind),
            span: self.plain(kind.byte_range().into()),
        });
        Some(Param { name, written, of: self.of.get(&node.id()).cloned() })
    }

    /// `span`, where no literal is in it: then it may be a type in words.
    fn plain(&self, span: Span) -> Option<Span> {
        (!self.literals.inside(span)).then_some(span)
    }
}
