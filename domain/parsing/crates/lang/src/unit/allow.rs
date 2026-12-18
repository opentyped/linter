//! A `linter:allow` comment, which lets findings off: `linter:allow nesting -- why`.

use crate::text::Lines;

/// What one starts with, after its comment's marks.
const ALLOW: &str = "linter:allow";
/// What follows that where it lets off in the whole file.
const FILE: &str = "-file";
/// What comes between its rules and why.
const WHY: &str = "--";

/// A `linter:allow` comment: it lets some rules off in a place.
#[derive(Clone, Debug)]
pub struct Allow {
    /// The line it is on.
    pub line: u32,
    /// The rules, by the names the spec gives them.
    pub rules: Vec<String>,
    /// Why; empty when it does not say.
    pub why: String,
    /// Where it lets them off.
    pub(crate) reach: Reach,
}

/// Where a `linter:allow` comment holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Reach {
    /// In the whole file.
    File,
    /// On these lines.
    Lines(Lines),
}

impl Allow {
    /// The `linter:allow` comment `comment` is, on `line`, when it is one; `closing` ends a comment that has an
    /// end of its own, and `lines` gives where it holds when that is not the whole file.
    pub(crate) fn read(
        comment: &str,
        closing: &str,
        line: u32,
        lines: impl FnOnce() -> Lines,
    ) -> Option<Self> {
        let text = comment.trim_start_matches(|letter: char| !letter.is_alphanumeric());
        let text = text.lines().next()?;
        let text = text.strip_suffix(closing).unwrap_or(text).strip_prefix(ALLOW)?;
        let (rules, why) = text.split_once(WHY).unwrap_or((text, ""));
        let file = rules.strip_prefix(FILE);
        // Its word ends where its rules start: `linter:allowed` is none.
        let rules = Some(file.unwrap_or(rules));
        let rules = rules.filter(|rules| rules.is_empty() || rules.starts_with([',', ' ']))?;
        let reach = if file.is_some() { Reach::File } else { Reach::Lines(lines()) };
        let rules = rules.split([',', ' ']).filter(|rule| !rule.is_empty()).map(str::to_owned);
        Some(Self { line, rules: rules.collect(), why: why.trim().to_owned(), reach })
    }

    /// Whether it holds on `line`; what is on no line is the file's.
    #[must_use]
    pub fn reaches(&self, line: Option<u32>) -> bool {
        match self.reach {
            Reach::File => true,
            Reach::Lines(lines) => line.is_some_and(|line| lines.holds(line)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Allow, Reach};
    use crate::text::Lines;

    #[test]
    fn its_word_ends_where_its_rules_start() {
        let read = |comment| Allow::read(comment, "", 1, || Lines::one(1));
        let allow = read("// linter:allow-file nesting, slim -- why").map(|allow| allow.reach);
        assert_eq!(allow, Some(Reach::File));
        assert!(read("// linter:allowed nesting").is_none());
        assert!(read("// linter:allow-filed nesting").is_none());
    }
}
