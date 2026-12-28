use std::fmt::{self, Formatter};

pub(super) fn show(f: &mut Formatter, lines: &[String]) -> fmt::Result {
    lines.iter().try_for_each(|line| writeln!(f, "annotation: {line}"))
}
