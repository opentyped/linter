//! A package's subpaths: those it exports to others, and those it imports for itself.
//! <https://nodejs.org/api/packages.html#package-entry-points>,
//! <https://nodejs.org/api/packages.html#subpath-imports>.

use std::cmp::Reverse;

use anyhow::Result;
use pack::{
    Entry, Key, Text,
    contract::aliases::{Alias, Location, Settings},
    json::{Document, Value},
};

/// `exports`, or else what `types` and `main` say. Where there are `exports`, nothing else of the
/// package is to be had.
pub(crate) fn entries(document: Value) -> Vec<Entry> {
    let entry = |name: &str, path: &str| Entry { name: name.to_owned(), path: path.into() };
    let Some(exports) = document.at("exports") else {
        let whole = ["types", "typings", "main"].into_iter();
        return whole.filter_map(|key| Some(entry("", document.at(key)?.text()?))).collect();
    };
    let itself = exports.entries().all(|(key, _)| !key.name.starts_with('.'));
    let named: Vec<(String, Value)> = if itself {
        vec![(String::new(), exports)]
    } else {
        let own = |name: &str| name.trim_start_matches('.').trim_start_matches('/').to_owned();
        exports.entries().map(|(key, value)| (own(key.name), value)).collect()
    };
    let mut entries = vec![entry("*", "")];
    for (name, value) in named {
        // A directory, as was written before there was `*`.
        let all = if name.ends_with('/') { "*" } else { "" };
        let name = format!("{name}{all}");
        let mut paths = Vec::new();
        leaves(value, &mut |path: &str| paths.push(format!("{path}{all}")));
        // `null` takes out what another name has.
        if paths.is_empty() {
            paths.push(String::new());
        }
        entries.extend(paths.iter().map(|path| entry(&name, path)));
    }
    entries
}

/// `imports`: names only the package itself has.
pub(crate) fn imports(text: &Text) -> Result<Settings> {
    let document = Document::strict(text)?;
    let Some(all) = document.root().at("imports") else {
        return Ok(Settings::default());
    };
    let rows = all.entries().map(|(key, value)| {
        let mut paths = Vec::new();
        leaves(value, &mut |path| paths.push(path.to_owned()));
        // Any other is of another package.
        let paths = paths.into_iter().filter(|path| path.starts_with("./"));
        Alias { name: key.name.to_owned(), targets: paths.map(Location::Writer).collect() }
    });
    let mut aliases: Vec<_> = rows.collect();
    // Node prefers the longest prefix, then the longest suffix. The shared matcher
    // takes the first alias on a prefix tie, as TypeScript paths require.
    aliases.sort_by_key(|alias| Reverse((alias.name.find('*'), alias.name.len())));
    // Node skips `#db/*config` for `#db/config` because `*` would be empty.
    // The shared matcher accepts empty captures, so make that choice explicit.
    for index in 0..aliases.len() {
        let Some((prefix, suffix)) = aliases[index].name.split_once('*') else { continue };
        let name = format!("{prefix}{suffix}");
        if name.contains('*') || name.ends_with('/') || aliases.iter().any(|a| a.name == name) {
            continue;
        }
        let targets = fallback(&aliases, &name).unwrap_or_default();
        aliases.push(Alias { name, targets });
    }
    Ok(Settings { aliases: Some(aliases), ..Settings::default() })
}

/// Targets of the first pattern that captures at least one character of `name`.
fn fallback(aliases: &[Alias], name: &str) -> Option<Vec<Location>> {
    aliases.iter().find_map(|alias| {
        let (prefix, suffix) = alias.name.split_once('*')?;
        let capture = name.strip_prefix(prefix)?.strip_suffix(suffix)?;
        if capture.is_empty() {
            return None;
        }
        let targets = alias.targets.iter().filter_map(|target| {
            let Location::Writer(path) = target else { return None };
            Some(Location::Writer(path.replace('*', capture)))
        });
        Some(targets.collect())
    })
}

/// Gives `take` every text in `value`: under conditions, one name has several files. What says the
/// types of what is there comes first, as `tsc` has it.
fn leaves(value: Value, take: &mut impl FnMut(&str)) {
    if let Some(text) = value.text() {
        take(text);
    }
    let is_types = |(key, _): &(Key, Value)| key.name.starts_with("types");
    let (types, rest): (Vec<_>, Vec<_>) = value.entries().partition(is_types);
    types.into_iter().chain(rest).for_each(|(_, one)| leaves(one, take));
    value.items().for_each(|one| leaves(one, take));
}

#[cfg(test)]
mod tests {
    use pack::Text;

    use super::imports;

    #[test]
    fn reads_what_only_the_package_names() -> anyhow::Result<()> {
        let text = r##"{ "imports": { "#db/*": "./src/db/*.js", "#far": { "node": "far" } } }"##;
        let aliases = imports(&Text::from(text))?.aliases.unwrap_or_default();
        let count = aliases.iter().map(|one| (&*one.name, one.targets.len()));
        assert_eq!(count.collect::<Vec<_>>(), [("#db/*", 1), ("#far", 0)]);
        Ok(())
    }
}
