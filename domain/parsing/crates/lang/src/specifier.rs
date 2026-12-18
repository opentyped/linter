//! One thing an import's own text names.

use crate::definition::ModuleSystem;

/// One path an import's text names, groups spread, and the name the text gives it, if it gives
/// one.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Specifier {
    pub(crate) path: String,
    pub(crate) alias: Option<String>,
    /// Whether it is from the root: `::a`.
    pub(crate) rooted: bool,
    /// Whether it is everything in the path: `a::*`.
    pub(crate) all: bool,
}

impl Specifier {
    /// Every one `text` imports, as `modules` writes them: `a::{b, c as d}` is `a::b` and `a::c`.
    pub(crate) fn read(text: &str, modules: &ModuleSystem) -> Vec<Self> {
        let text = modules
            .spelling
            .keyword
            .as_ref()
            .and_then(|word| text.strip_prefix(word.as_str()))
            .unwrap_or(text);
        let mut paths = Vec::new();
        match modules.spelling.groups {
            Some(marks) => apart(marks, text).for_each(|one| spread(marks, "", one, &mut paths)),
            None => paths.push(text.to_owned()),
        }
        let read = paths.iter().map(|path| Self::one(path, modules));
        read.filter(|specifier| !specifier.path.is_empty()).collect()
    }

    /// The one `text` is, without groups.
    fn one(text: &str, modules: &ModuleSystem) -> Self {
        let aliased = modules.spelling.alias.iter().find_map(|word| text.split_once(word.as_str()));
        let (path, alias) = aliased.map_or((text, None), |(path, alias)| (path, Some(alias)));
        let path: String = path.split_whitespace().collect();
        let without = |end: &str| path.strip_suffix(end)?.strip_suffix(modules.separator.as_str());
        let whole = modules.spelling.itself.as_deref().and_then(without);
        let all = modules.spelling.all.iter().find_map(|all| without(all));
        let (path, rooted) = modules.unrooted(all.or(whole).unwrap_or(&path));
        let path = path.to_owned();
        let alias = alias.map(|alias| alias.trim().to_owned());
        Self { all: all.is_some(), path, rooted, alias }
    }
}

/// The imports in `text` that are beside each other: `a.{b, c}, d` is two.
fn apart([open, next, close]: [char; 3], text: &str) -> impl Iterator<Item = &str> {
    let mut depth = 0;
    text.split(move |letter| {
        depth += i32::from(letter == open) - i32::from(letter == close);
        letter == next && depth == 0
    })
}

/// Adds every path of `text` after `before`, its groups opened.
fn spread([open, next, close]: [char; 3], before: &str, text: &str, paths: &mut Vec<String>) {
    let Some((prefix, group)) = text.split_once(open) else {
        if !text.trim().is_empty() {
            paths.push(format!("{before}{}", text.trim()));
        }
        return;
    };
    let before = format!("{before}{}", prefix.trim());
    let (mut depth, mut start) = (0, 0);
    for (at, letter) in group.char_indices() {
        if letter == open {
            depth += 1;
        } else if letter == close && depth > 0 {
            depth -= 1;
        } else if depth == 0 && (letter == next || letter == close) {
            spread([open, next, close], &before, &group[start..at], paths);
            start = at + letter.len_utf8();
        }
        if letter == close && start == at + letter.len_utf8() {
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
        spread(
            ['{', ',', '}'],
            "",
            "crate::{api::State, models::{self, wallet::{Id as W, db}}}",
            &mut paths,
        );
        let expected = [
            "crate::api::State",
            "crate::models::self",
            "crate::models::wallet::Id as W",
            "crate::models::wallet::db",
        ];
        assert_eq!(paths, expected);
    }
}
