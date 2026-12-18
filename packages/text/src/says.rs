use crate::names::is_letter;

/// Whether `text` has `term` by itself, no character of a name touching it: `git` is said in
/// `run git add`, and not in `digit`.
#[must_use]
pub fn says(text: &str, term: &str) -> bool {
    let part = |letter: Option<char>| letter.is_some_and(is_letter);
    text.match_indices(term).any(|(at, _)| {
        let (before, after) = (&text[..at], &text[at + term.len()..]);
        !part(before.chars().next_back()) && !part(after.chars().next())
    })
}

#[cfg(test)]
mod tests {
    use super::says;

    #[test]
    fn a_term_is_said_by_itself() {
        assert!(says("run git add", "git") && says("a/b.txt", "b.txt"));
        assert!(!says("digit", "git") && !says("my_git", "git"));
        assert!(says("a .json file", ".json") && !says("package.json", ".json"));
    }
}
