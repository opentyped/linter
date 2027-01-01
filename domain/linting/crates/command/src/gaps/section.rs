use std::fmt::{self, Display, Formatter};

/// A part of the gaps: a title, and the lines below it.
#[derive(Debug)]
pub(super) struct Section {
    /// What its lines are.
    title: String,
    /// One for each of them, in their order.
    lines: Vec<String>,
}

impl Section {
    pub(super) fn new(title: impl Into<String>, lines: impl IntoIterator<Item = String>) -> Self {
        Self { title: title.into(), lines: lines.into_iter().collect() }
    }

    /// Omit empty sections. At a limit of zero, still show how many lines were omitted.
    pub(super) fn cut(mut self, max: usize) -> Option<Self> {
        if self.lines.is_empty() {
            return None;
        }
        let more = self.lines.len().saturating_sub(max);
        self.lines.truncate(max);
        self.lines.extend((more > 0).then(|| format!("and {more} more")));
        Some(self)
    }
}

/// Its title, and below it each line, indented.
impl Display for Section {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        writeln!(f, "{}:", self.title)?;
        self.lines.iter().try_for_each(|line| writeln!(f, "  {line}"))
    }
}
