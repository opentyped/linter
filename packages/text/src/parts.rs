/// The parts of `text` between its `next` marks outside every group from `open` to `close`:
/// `a.{b, c}, d` is `a.{b, c}` and ` d` by `,` outside `{` and `}`.
pub fn parts(text: &str, [open, next, close]: [char; 3]) -> impl Iterator<Item = &str> {
    let mut depth = 0;
    text.split(move |letter| {
        let parts = letter == next && depth == 0;
        depth += i32::from(letter == open) - i32::from(letter == close);
        parts
    })
}

#[cfg(test)]
mod tests {
    use super::parts;

    #[test]
    fn a_text_is_parted_outside_its_groups() {
        let found: Vec<&str> = parts("a.{b, {c}}, d", ['{', ',', '}']).collect();
        assert_eq!(found, ["a.{b, {c}}", " d"]);
        // What a group holds ends at the close that is not of a group inside it.
        assert_eq!(parts("b, {c}} d", ['{', '}', '}']).next(), Some("b, {c}"));
    }
}
