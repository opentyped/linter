/// `text` on one line: each run of white space in it, the ends of lines too, one space, and none
/// at either end: `fn a(\n    b: u8,\n)` is `fn a( b: u8, )`.
#[must_use]
pub fn flat(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::flat;

    #[test]
    fn a_text_is_one_line_its_spaces_one() {
        assert_eq!(flat(" fn a(\n    b: u8,\n\t) "), "fn a( b: u8, )");
        assert_eq!((flat(""), flat(" \n ")), (String::new(), String::new()));
    }
}
