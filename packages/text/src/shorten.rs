/// The longest head of `text` within `bytes` that ends where a line does, and how many lines that are not empty are
/// left after it: all of it, and none, when it fits. When even its first line is longer, as much of that as fits,
/// cut where a character ends.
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
        // Two bytes each: a letter is never cut in two.
        assert_eq!(shorten("éé\nb", 3), ("é", 2));
    }
}
