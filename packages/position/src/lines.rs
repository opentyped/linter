use crate::Line;

/// Whole lines of a text, from 1: the first and the last.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lines {
    /// The first.
    pub first: Line,
    /// The last.
    pub last: Line,
}

impl Lines {
    /// One line.
    #[must_use]
    pub const fn one(line: Line) -> Self {
        Self { first: line, last: line }
    }

    /// The selected line and up to `radius` lines on each side.
    #[must_use]
    pub fn around(line: u32, radius: u32) -> Self {
        Self {
            first: line.saturating_sub(radius).max(1).into(),
            last: line.saturating_add(radius).into(),
        }
    }

    /// The lines present in `text`, without their line endings. A start before line 1
    /// selects from the beginning. An empty or reversed range selects nothing.
    pub fn select(self, text: &str) -> impl Iterator<Item = &str> {
        let start = self.first.index();
        let end = u32::from(self.last) as usize;
        text.lines().skip(start).take(end.saturating_sub(start))
    }

    /// How many there are.
    #[must_use]
    pub fn count(self) -> u32 {
        u32::from(self.last).checked_sub(self.first.into()).map_or(0, |n| n.saturating_add(1))
    }

    /// Whether `other`, a line or lines, is among them.
    #[must_use]
    pub fn holds(self, other: impl Into<Self>) -> bool {
        let other = other.into();
        self.first <= other.first && other.last <= self.last
    }
}

impl From<Line> for Lines {
    fn from(line: Line) -> Self {
        Self::one(line)
    }
}

#[cfg(test)]
mod tests {
    use super::Lines;

    #[test]
    fn inclusive_selection() {
        let text = "a\r\n\r\nβ\r\nlast\n";
        let select = |first: u32, last: u32| {
            Lines { first: first.into(), last: last.into() }.select(text).collect::<Vec<_>>()
        };
        assert_eq!(select(0, 1), ["a"]);
        assert_eq!(select(2, 3), ["", "β"]);
        assert_eq!(select(4, u32::MAX), ["last"]);
        for (first, last) in [(0, 0), (3, 2), (5, 5)] {
            assert!(select(first, last).is_empty());
        }
    }

    #[test]
    fn bounded_windows() {
        let first = Lines::around(1, 1);
        assert_eq!(first.select("a\nb\nc").collect::<Vec<_>>(), ["a", "b"]);
        let last = Lines::around(u32::MAX, 30);
        assert_eq!(last.count(), 31);
        assert_eq!(last.select("a\nb").next(), None);
    }
}
