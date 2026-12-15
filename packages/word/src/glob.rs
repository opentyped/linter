/// Whether all of `text` matches `pattern`: `*` is any run of characters, `|` separates
/// alternatives (`get_*|find_*`).
#[must_use]
pub fn matches(pattern: &str, text: &str) -> bool {
    pattern.split('|').any(|one| matches_one(one.trim(), text))
}

/// Whether something that starts with `start` matches `pattern`. One that starts with `*` is
/// about how names end: where they start says nothing of it.
#[must_use]
pub fn reaches(pattern: &str, start: &str) -> bool {
    pattern.split('|').any(|one| match one.trim().split_once('*') {
        Some((fixed, _)) => {
            !fixed.is_empty() && (fixed.starts_with(start) || start.starts_with(fixed))
        }
        None => one.trim().starts_with(start),
    })
}

/// Whether `text` has `word` by itself: `git` is in `run git add`, and not in `digit`.
#[must_use]
pub fn says(text: &str, word: &str) -> bool {
    let part = |letter: Option<char>| letter.is_some_and(|it| it.is_alphanumeric() || it == '_');
    text.match_indices(word).any(|(at, _)| {
        let (before, after) = (&text[..at], &text[at + word.len()..]);
        !part(before.chars().next_back()) && !part(after.chars().next())
    })
}

fn matches_one(pattern: &str, text: &str) -> bool {
    let Some((start, rest)) = pattern.split_once('*') else {
        return pattern == text;
    };
    let Some(mut text) = text.strip_prefix(start) else {
        return false;
    };
    let mut parts: Vec<&str> = rest.split('*').collect();
    let end = parts.pop().unwrap_or_default();
    for part in parts {
        let Some(at) = text.find(part) else {
            return false;
        };
        text = &text[at + part.len()..];
    }
    text.ends_with(end)
}

#[cfg(test)]
mod tests {
    use super::{matches, reaches, says};

    #[test]
    fn words_by_themselves() {
        assert!(says("run git add", "git") && says("a/b.txt", "b.txt"));
        assert!(!says("digit", "git") && !says("my_git", "git"));
    }

    #[test]
    fn globs() {
        assert!(matches("get_*|find_*", "find_page"));
        assert!(!matches("get_*|find_*", "fetch_page"));
        assert!(matches("*::db::*", "crate::models::wallet::db::get"));
        assert!(matches("&mut *Conn", "&mut dsql::Conn") && matches("*", ""));
        assert!(!matches("a*a", "a") && !matches("get", "get_by"));
        assert!(reaches("std::io::std*", "std::io::") && reaches("std::fs*", "std::"));
        assert!(reaches("std::fs*", "std::fs::") && !reaches("std::fs*", "std::io::"));
        assert!(!reaches("*::db::*", "std::io::"));
    }
}
