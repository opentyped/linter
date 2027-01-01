/// Return the text and zero if it fits. Otherwise cut before the last LF in the
/// byte budget, keeping a preceding CR. With no LF, cut at a UTF-8 boundary.
/// Count only nonempty lines in the omitted suffix.
#[must_use]
pub fn shorten(text: &str, bytes: usize) -> (&str, usize) {
    if text.len() <= bytes {
        return (text, 0);
    }
    let end = text.floor_char_boundary(bytes);
    let (head, rest) = text.split_at(text[..end].rfind('\n').unwrap_or(end));
    (head, rest.lines().filter(|line| !line.is_empty()).count())
}

#[cfg(test)]
mod tests {
    use super::shorten;

    #[test]
    fn a_text_is_cut_after_its_last_whole_line() {
        // The empty line left is not counted.
        assert_eq!(shorten("ab\ncd\n\nef", 6), ("ab\ncd", 1));
        assert_eq!(shorten("ab\ncd", 5), ("ab\ncd", 0));
        assert_eq!(shorten("ab\r\ncd", 4), ("ab\r", 1));
        // Two bytes each: a letter is never cut in two.
        assert_eq!(shorten("éé\nb", 3), ("é", 2));
    }
}
