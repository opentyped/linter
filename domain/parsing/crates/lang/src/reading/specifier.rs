//! One thing an import's own text names.

use crate::definition::ModuleSystem;

/// One path an import's text names, groups spread, and the name the text gives it, if it gives
/// one.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Specifier {
    /// The path, without the joint it starts with where it is rooted.
    pub(crate) path: String,
    /// The name the text gives it: `d` of `c as d`.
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
            Some(marks) => spread(marks, "", text, &mut paths),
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

/// The parts of `text` that `next` parts outside every group: `a.{b, c}, d` is two.
fn apart([open, next, close]: [char; 3], text: &str) -> impl Iterator<Item = &str> {
    let mut depth = 0;
    text.split(move |letter| {
        let parts = letter == next && depth == 0;
        depth += i32::from(letter == open) - i32::from(letter == close);
        parts
    })
}

/// Adds every path of `text` after `before`, its groups opened: each part beside the others is
/// `before` and itself, or, where it opens a group, what is in the group after its prefix.
fn spread(marks @ [open, _, close]: [char; 3], before: &str, text: &str, paths: &mut Vec<String>) {
    for part in apart(marks, text) {
        match part.split_once(open) {
            Some((prefix, group)) => {
                // What the group holds ends at the close that is not of a group inside it.
                let inside = apart([open, close, close], group).next().unwrap_or_default();
                spread(marks, &format!("{before}{}", prefix.trim()), inside, paths);
            }
            None if part.trim().is_empty() => {}
            None => paths.push(format!("{before}{}", part.trim())),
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
