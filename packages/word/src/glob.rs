/// Whether all of `text` matches `pattern`: `*` is any run of characters, `|` separates
/// alternatives (`get_*|find_*`).
#[must_use]
pub fn matches(pattern: &str, text: &str) -> bool {
    pattern.split('|').any(|one| matches_one(one.trim(), text))
}

/// The first of `patterns` that `text` matches.
#[must_use]
pub fn find<'a>(patterns: &'a [String], text: &str) -> Option<&'a String> {
    patterns.iter().find(|pattern| matches(pattern, text))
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
    use super::matches;

    #[test]
    fn globs() {
        assert!(matches("get_*|find_*", "find_page"));
        assert!(!matches("get_*|find_*", "fetch_page"));
        assert!(matches("*::db::*", "crate::models::wallet::db::get"));
        assert!(matches("&mut *Conn", "&mut dsql::Conn") && matches("*", ""));
        assert!(!matches("a*a", "a") && !matches("get", "get_by"));
    }
}
