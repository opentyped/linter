//! What an import's own text names.

use crate::definition::Imports;

/// A path in an import, and the name the import gives it, if it gives one.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Import {
    pub(crate) path: String,
    pub(crate) alias: Option<String>,
    /// Whether it is everything in the path: `a::*`.
    pub(crate) all: bool,
}

impl Imports {
    /// Every path `text` imports: `a::{b, c as d}` is `a::b` and `a::c`.
    pub(crate) fn read(&self, text: &str) -> Vec<Import> {
        let mut paths = Vec::new();
        if self.names.groups {
            spread("", text, &mut paths);
        } else {
            paths.push(text.to_owned());
        }
        paths.iter().map(|path| self.one(path)).filter(|import| !import.path.is_empty()).collect()
    }

    fn one(&self, text: &str) -> Import {
        let aliased = self.names.alias.as_ref().and_then(|word| text.split_once(word.as_str()));
        let (path, alias) = aliased.map_or((text, None), |(path, alias)| (path, Some(alias)));
        let path: String = path.split_whitespace().collect();
        let without = |end: &str| path.strip_suffix(end)?.strip_suffix(self.separator.as_str());
        let (all, whole) = (without("*"), self.names.itself.as_deref().and_then(without));
        let path = all.or(whole).unwrap_or(&path).to_owned();
        Import { all: all.is_some(), path, alias: alias.map(|alias| alias.trim().to_owned()) }
    }
}

/// Adds every path of `text` after `before`, its braces opened.
fn spread(before: &str, text: &str, paths: &mut Vec<String>) {
    let Some((prefix, group)) = text.split_once('{') else {
        if !text.trim().is_empty() {
            paths.push(format!("{before}{}", text.trim()));
        }
        return;
    };
    let before = format!("{before}{}", prefix.trim());
    let (mut depth, mut start) = (0, 0);
    for (at, letter) in group.char_indices() {
        match letter {
            '{' => depth += 1,
            '}' if depth > 0 => depth -= 1,
            ',' | '}' if depth == 0 => {
                spread(&before, &group[start..at], paths);
                start = at + 1;
            }
            _ => {}
        }
        if letter == '}' && start == at + 1 {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::spread;

    #[test]
    fn groups_spread() {
        let mut paths = Vec::new();
        spread("", "crate::{api::State, models::{self, wallet::{Id as W, db}}}", &mut paths);
        let expected = [
            "crate::api::State",
            "crate::models::self",
            "crate::models::wallet::Id as W",
            "crate::models::wallet::db",
        ];
        assert_eq!(paths, expected);
    }
}
