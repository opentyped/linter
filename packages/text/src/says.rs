use crate::names::is_letter;

/// Whether `text` has `word` by itself: `git` is in `run git add`, and not in `digit`.
#[must_use]
pub fn says(text: &str, word: &str) -> bool {
    let part = |letter: Option<char>| letter.is_some_and(is_letter);
    text.match_indices(word).any(|(at, _)| {
        let (before, after) = (&text[..at], &text[at + word.len()..]);
        !part(before.chars().next_back()) && !part(after.chars().next())
    })
}

#[cfg(test)]
mod tests {
    use super::says;

    #[test]
    fn words_by_themselves() {
        assert!(says("run git add", "git") && says("a/b.txt", "b.txt"));
        assert!(!says("digit", "git") && !says("my_git", "git"));
    }
}
