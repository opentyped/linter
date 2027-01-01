use crate::{Line, Lines};
use std::ops::Range;

/// Byte offsets for repeated lookups in one text. The text stays with the caller.
///
/// `line_at` locates a cursor. Only complete or unterminated lines of text can be selected.
///
/// ```
/// use position::{Line, LineIndex, Lines};
///
/// let text = "a\r\nβ\n";
/// let index = LineIndex::from(text);
/// let range = index.byte_range(Lines::one(Line::from(2))).unwrap();
/// assert_eq!(&text[range], "β\n");
/// assert_eq!(index.line_count(), 2);
/// assert_eq!(index.line_at(text.len()), Line::from(3));
/// ```
#[derive(Debug, Default)]
pub struct LineIndex {
    /// The byte just past each LF, including an LF at the end of the text.
    breaks: Vec<usize>,
    end: usize,
}

impl From<&str> for LineIndex {
    fn from(text: &str) -> Self {
        let breaks = text.match_indices('\n').map(|(at, _)| at + 1).collect();
        Self { breaks, end: text.len() }
    }
}

impl LineIndex {
    /// Lines start at one. A cursor past the end stays on the line at EOF.
    /// Empty text has a cursor on line one.
    #[must_use]
    pub fn line_at(&self, byte: usize) -> Line {
        let before = self.breaks.partition_point(|&next| next <= byte);
        Line::from((before + 1) as u32)
    }

    /// Count lines as `str::lines` does. A final LF ends a line without adding another.
    #[must_use]
    pub fn line_count(&self) -> usize {
        let last = self.breaks.last().copied().unwrap_or(0);
        self.breaks.len() + usize::from(last < self.end)
    }

    /// Bytes covering `first` through `last`, including their original line endings.
    /// Zero, reversed or missing lines have no range.
    #[must_use]
    pub fn byte_range(&self, lines: Lines) -> Option<Range<usize>> {
        let first = u32::from(lines.first) as usize;
        let last = u32::from(lines.last) as usize;
        if first == 0 || last < first || last > self.line_count() {
            return None;
        }
        let start = if first == 1 { 0 } else { self.breaks[first - 2] };
        let end = self.breaks.get(last - 1).copied().unwrap_or(self.end);
        Some(start..end)
    }
}
