use std::iter;

/// Names may contain alphanumeric characters and underscores.
#[must_use]
pub fn is_letter(letter: char) -> bool {
    letter.is_alphanumeric() || letter == '_'
}

/// Yield each maximal run of name characters and its starting byte offset.
pub fn names(text: &str) -> impl Iterator<Item = (usize, &str)> {
    let mut at = 0;
    iter::from_fn(move || {
        let start = at + text[at..].find(is_letter)?;
        let end =
            text[start..].find(|letter| !is_letter(letter)).map_or(text.len(), |end| start + end);
        at = end;
        Some((start, &text[start..end]))
    })
}

#[cfg(test)]
mod tests {
    use super::names;

    #[test]
    fn names_are_the_runs_of_what_may_be_in_one() {
        let found: Vec<(usize, &str)> = names("a.b(c_1) é9!next").collect();
        assert_eq!(found, [(0, "a"), (2, "b"), (4, "c_1"), (9, "é9"), (13, "next")]);
        assert_eq!(names(" .() ").count(), 0);
    }
}
