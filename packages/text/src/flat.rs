/// `text` on one line: each run of white space in it, the ends of lines too, one space, and none
/// at either end: `fn a(\n    b: u8,\n)` is `fn a( b: u8, )`.
#[must_use]
pub fn flat(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Compare non-whitespace characters in order. Even a new gap inside a word is ignored.
#[must_use]
pub fn same_ignoring_whitespace(left: &str, right: &str) -> bool {
    let keep = |c: &char| !c.is_whitespace();
    left.chars().filter(keep).eq(right.chars().filter(keep))
}

#[cfg(test)]
mod tests {
    use super::{flat, same_ignoring_whitespace};

    #[test]
    fn spacing_does_not_change_content() {
        assert!(same_ignoring_whitespace("Wait 3 seconds.", "Wait3\nse\tconds\u{2003}."));
        assert!(!same_ignoring_whitespace("Wait 3 seconds.", "Wait 4 seconds."));
        assert!(!same_ignoring_whitespace("a", "a."));
    }

    #[test]
    fn a_text_is_one_line_its_spaces_one() {
        assert_eq!(flat(" fn a(\n    b: u8,\n\t) "), "fn a( b: u8, )");
        assert_eq!((flat(""), flat(" \n ")), (String::new(), String::new()));
    }
}
