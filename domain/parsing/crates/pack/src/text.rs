use position::{Line, LineIndex};

/// The content of a file, without the mark some editors start one with: it is no part of what is
/// said, and would put every place in it one off.
pub struct Text {
    content: String,
    lines: LineIndex,
}

impl Text {
    /// What the file says.
    #[must_use]
    pub fn content(&self) -> &str {
        &self.content
    }

    /// The one-based line at a byte offset in [`Self::content`]. An offset past the
    /// end stays at EOF. A final newline puts EOF on the next line.
    ///
    /// ```
    /// let text = pack::Text::from("\u{feff}α\nitem");
    /// let offset = text.content().find("item").unwrap();
    /// assert_eq!(u32::from(text.line_of(offset)), 2);
    /// ```
    #[must_use]
    pub fn line_of(&self, offset: usize) -> Line {
        self.lines.line_at(offset)
    }
}

impl From<&str> for Text {
    fn from(text: &str) -> Self {
        let content = text.strip_prefix('\u{feff}').unwrap_or(text).to_owned();
        let lines = LineIndex::from(content.as_str());
        Self { content, lines }
    }
}

#[cfg(test)]
mod tests {
    use super::Text;
    use crate::Line;

    #[test]
    fn counts_lines_without_the_mark() {
        let text = Text::from("\u{feff}a\nb\n");
        assert_eq!(text.content(), "a\nb\n");
        let lines = [0, 1, 2, 4, 99].map(|place| u32::from(text.line_of(place)));
        assert_eq!(lines, [1, 1, 2, 3, 3]);
        assert_eq!(Text::from("").line_of(0), Line::from(1));
    }
}
