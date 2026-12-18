mod line;

pub use line::Line;

/// The content of a file, without the mark some editors start one with: it is no part of what is
/// said, and would put every place in it one off.
pub struct Text {
    content: String,
    /// Where each line starts, the first at 0.
    starts: Vec<usize>,
}

impl Text {
    /// What the file says.
    #[must_use]
    pub fn content(&self) -> &str {
        &self.content
    }

    /// The line a byte `place` of the content is on: one past the end is on the last.
    #[must_use]
    pub fn line_of(&self, place: usize) -> Line {
        let place = place.min(self.content.len());
        Line::from(self.starts.partition_point(|start| *start <= place) as u32)
    }
}

impl From<&str> for Text {
    fn from(text: &str) -> Self {
        let content = text.strip_prefix('\u{feff}').unwrap_or(text).to_owned();
        let after = content.match_indices('\n').map(|(at, _)| at + 1);
        let starts = std::iter::once(0).chain(after).collect();
        Self { content, starts }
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
