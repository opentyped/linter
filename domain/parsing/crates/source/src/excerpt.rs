//! Some lines of a text.

use std::fmt::{self, Display, Formatter};

use lang::Lines;

/// Some whole lines of a text, one after another.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Excerpt {
    /// The number of the first, from 1.
    first: u32,
    /// Each of them, without its break.
    lines: Vec<String>,
}

impl Excerpt {
    /// The `lines` of `text`: those it has, where they go past its end.
    pub(crate) fn of(text: &str, lines: Lines) -> Self {
        let first = lines.first.max(1);
        let count = lines.last.saturating_sub(first - 1) as usize;
        let taken = text.lines().skip(first as usize - 1).take(count);
        Self { first, lines: taken.map(str::to_owned).collect() }
    }

    /// What is written on them, without their numbers.
    #[must_use]
    pub fn text(&self) -> String {
        self.lines.join("\n")
    }
}

/// Each line after its number and a tab, one on a line.
impl Display for Excerpt {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        for (at, line) in (self.first..).zip(&self.lines) {
            if at > self.first {
                f.write_str("\n")?;
            }
            write!(f, "{at}\t{line}")?;
        }
        Ok(())
    }
}
