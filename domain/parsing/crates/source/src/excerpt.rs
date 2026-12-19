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
    pub(crate) fn of(text: &str, lines: Lines) -> Self {
        let first = lines.first.max(Line::from(1));
        let count = u32::from(lines.last).saturating_sub(first.index() as u32) as usize;
        let taken = text.lines().skip(first.index()).take(count);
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
