use std::iter;

/// Whether `letter` may be in a name: a letter, a digit or `_`.
#[must_use]
pub fn is_letter(letter: char) -> bool {
    letter.is_alphanumeric() || letter == '_'
}

/// The names written in `text`, each with where it starts, as `str::match_indices` gives what it
/// finds: its longest runs of what may be in a name.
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
        let found: Vec<(usize, &str)> = names("a.b(c_1) é9!").collect();
        assert_eq!(found, [(0, "a"), (2, "b"), (4, "c_1"), (9, "é9")]);
        assert_eq!(names(" .() ").count(), 0);
    }
}
