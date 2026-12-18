use ::toml::{Spanned, de::DeValue};

use crate::{Key, Line, Text};

/// A value in a TOML document: text, a number, a list or a table of more.
#[derive(Clone, Copy)]
pub struct Item<'a> {
    node: &'a Spanned<DeValue<'a>>,
    /// What it was read from, which knows the lines.
    text: &'a Text,
}

impl<'a> Item<'a> {
    pub(super) const fn new(node: &'a Spanned<DeValue<'a>>, text: &'a Text) -> Self {
        Self { node, text }
    }

    /// What is at the path of keys `steps` in it, as `["package", "version"]`: a step on what is
    /// not a table finds nothing.
    #[must_use]
    pub fn at(self, steps: &[&str]) -> Option<Self> {
        let found = steps.iter().try_fold(self.node, |node, step| node.get_ref().get(*step));
        Some(Self::new(found?, self.text))
    }

    /// Its text, when it is a string: `1` has none.
    #[must_use]
    pub fn text(self) -> Option<&'a str> {
        self.node.get_ref().as_str()
    }

    /// Whether it is `true` or `false`, when it is either.
    #[must_use]
    pub fn boolean(self) -> Option<bool> {
        self.node.get_ref().as_bool()
    }

    /// What it has, when it is a list, in order.
    pub fn items(self) -> impl Iterator<Item = Self> {
        let all = self.node.get_ref().as_array().into_iter().flatten();
        all.map(move |one| Self::new(one, self.text))
    }

    /// The strings it has, when it is a list, in order: `["a", 1]` has `a`.
    pub fn texts(self) -> impl Iterator<Item = &'a str> {
        self.items().filter_map(Self::text)
    }

    /// Each key it has, when it is a table, and what is under it.
    pub fn entries(self) -> impl Iterator<Item = (Key<'a>, Self)> {
        let all = self.node.get_ref().as_table().into_iter().flatten();
        all.map(move |(name, one)| {
            let key = Key { name: name.get_ref(), line: self.text.line_of(name.span().start) };
            (key, Self::new(one, self.text))
        })
    }

    /// The line it starts on.
    #[must_use]
    pub fn line(self) -> Line {
        self.text.line_of(self.node.span().start)
    }
}
