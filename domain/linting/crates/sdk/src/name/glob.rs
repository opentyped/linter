//! One glob of words, as a pattern has it: alternatives at `|`, `*` any run of characters.

/// Whether all of `text` matches `glob`: `*` is any run of characters, `/` too, and `|` separates
/// alternatives (`get_*|find_*`).
pub(crate) fn matches(glob: &str, text: &str) -> bool {
    glob.split('|').any(|one| matches_one(one.trim(), text))
}

/// Whether something that starts with `start` matches `glob`. One that starts with `*` is about how
/// names end: where they start says nothing of it.
pub(crate) fn reaches(glob: &str, start: &str) -> bool {
    glob.split('|').any(|one| match one.trim().split_once('*') {
        Some((fixed, _)) => {
            !fixed.is_empty() && (fixed.starts_with(start) || start.starts_with(fixed))
        }
        None => one.trim().starts_with(start),
    })
}

fn matches_one(glob: &str, text: &str) -> bool {
    let Some((start, rest)) = glob.split_once('*') else {
        return glob == text;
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
    use super::{matches, reaches};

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
