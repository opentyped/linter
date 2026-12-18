use jsonc_parser::{ast, common::Ranged as _};

use crate::{Key, Line, Text};

/// A value in a JSON document.
#[derive(Clone, Copy)]
pub struct Value<'a> {
    node: &'a ast::Value<'a>,
    /// What it was read from, which knows the lines.
    text: &'a Text,
}

impl<'a> Value<'a> {
    pub(super) const fn new(node: &'a ast::Value<'a>, text: &'a Text) -> Self {
        Self { node, text }
    }

    /// Its text, when it is a string: `1` has none.
    #[must_use]
    pub fn text(self) -> Option<&'a str> {
        self.node.as_string_lit().map(|string| &*string.value)
    }

    /// What is under `name`, when it is an object: the last, where `name` is there twice.
    #[must_use]
    pub fn at(self, name: &str) -> Option<Self> {
        let all = &self.node.as_object()?.properties;
        let last = all.iter().rfind(|one| one.name.as_str() == name)?;
        Some(Self::new(&last.value, self.text))
    }

    /// Each key it has, when it is an object, and what is under it: a key that is there twice is
    /// there once, where its last is.
    pub fn entries(self) -> impl Iterator<Item = (Key<'a>, Self)> {
        let all = self.node.as_object().map_or(&[][..], |object| &object.properties);
        let last =
            |at: usize| all[at + 1..].iter().all(|one| one.name.as_str() != all[at].name.as_str());
        let lasts = all.iter().enumerate().filter(move |(at, _)| last(*at));
        lasts.map(move |(_, one)| {
            let key = Key { name: one.name.as_str(), line: self.text.line_of(one.range.start) };
            (key, Self::new(&one.value, self.text))
        })
    }

    /// What it has, when it is a list, in order.
    pub fn items(self) -> impl Iterator<Item = Self> {
        let all = self.node.as_array().into_iter().flat_map(|list| &list.elements);
        all.map(move |one| Self::new(one, self.text))
    }

    /// The line it starts on.
    #[must_use]
    pub fn line(self) -> Line {
        self.text.line_of(self.node.start())
    }
}
