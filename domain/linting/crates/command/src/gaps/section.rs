use std::fmt::{self, Display, Formatter};

use super::max::Max;

/// A part of the gaps: a title, and the lines below it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Section {
    /// What its lines are.
    title: String,
    /// One for each of them, in their order.
    lines: Vec<String>,
}

impl Section {
    /// One with `title` above `lines`.
    pub(super) fn new(
        title: impl Into<String>,
        lines: impl IntoIterator<Item = impl Display>,
    ) -> Self {
        Self {
            title: title.into(),
            lines: lines.into_iter().map(|line| line.to_string()).collect(),
        }
    }

    /// Whether it has no line.
    pub(super) fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    /// The same with its first lines, `max` at most, and then how many more there are.
    #[must_use]
    pub(super) fn cut(mut self, Max(max): Max) -> Self {
        let more = self.lines.len().saturating_sub(max);
        self.lines.truncate(max);
        self.lines.extend((more > 0).then(|| format!("and {more} more")));
        self
    }
}

/// Its title, and below it each line, indented.
impl Display for Section {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        writeln!(f, "{}:", self.title)?;
        self.lines.iter().try_for_each(|line| writeln!(f, "  {line}"))
    }
}
