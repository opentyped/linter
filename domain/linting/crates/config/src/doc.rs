/// What `source`, a file of code, says of itself: the `//!` lines it begins with, that `linter describe` answers.
#[must_use]
pub fn doc(source: &str) -> String {
    let lines = source.lines().map_while(|line| line.strip_prefix("//!"));
    lines.map(|line| line.strip_prefix(' ').unwrap_or(line)).collect::<Vec<_>>().join("\n")
}

#[cfg(test)]
mod tests {
    use super::doc;

    #[test]
    fn is_what_a_file_starts_with() {
        assert_eq!(doc("//! One.\n//!\n//!     two\n\n//! not this\nfn f() {}"), "One.\n\n    two");
    }
}
