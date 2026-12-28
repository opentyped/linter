//! Some lines of a text.

use std::{
    fmt::{self, Display, Formatter},
    iter,
};

use position::{Line, Lines};

/// Some whole lines of a text, one after another.
#[derive(Debug)]
pub struct Excerpt {
    /// The first.
    first: Line,
    /// Each of them, without its break.
    lines: Vec<String>,
}

impl Excerpt {
    /// The `lines` of `text`: those it has, where they go past its end.
    #[must_use]
    pub fn of(text: &str, lines: Lines) -> Self {
        let first = lines.first.max(Line::from(1));
        Self { first, lines: lines.select(text).map(str::to_owned).collect() }
    }

    /// The inclusive range actually shown, clipped to the end of the file.
    #[must_use]
    pub fn range(&self) -> Option<Lines> {
        let offset = self.lines.len().checked_sub(1)? as u32;
        Some(Lines { first: self.first, last: (u32::from(self.first) + offset).into() })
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
        let numbers = iter::successors(Some(self.first), |at| Some(at.next()));
        for (at, line) in numbers.zip(&self.lines) {
            if at > self.first {
                f.write_str("\n")?;
            }
            write!(f, "{at}\t{line}")?;
        }
        Ok(())
    }
}
