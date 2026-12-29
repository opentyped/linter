//! Terminal formatting shared by search results.

use std::fmt::{self, Display, Formatter};

/// Each of `all` on a line of its own, or that there is none.
pub(super) fn lines(f: &mut Formatter, all: &[impl Display]) -> fmt::Result {
    if all.is_empty() {
        return writeln!(f, "nothing");
    }
    all.iter().try_for_each(|one| writeln!(f, "{one}"))
}

pub(super) fn annotations(f: &mut Formatter, lines: &[String]) -> fmt::Result {
    lines.iter().try_for_each(|line| writeln!(f, "annotation: {}", io::terminal_text(line)))
}
