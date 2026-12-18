//! A package's subpaths: those it exports to others, and those it imports for itself.
//! <https://nodejs.org/api/packages.html#package-entry-points>,
//! <https://nodejs.org/api/packages.html#subpath-imports>.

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
    let aliases = document.root().at("imports").map(|all| {
        let rows = all.entries().map(|(key, value)| {
            let mut paths = Vec::new();
            leaves(value, &mut |path| paths.push(path.to_owned()));
            // Any other is of another package.
            let paths = paths.into_iter().filter(|path| path.starts_with("./"));
            Alias { name: key.name.to_owned(), targets: paths.map(Location::Writer).collect() }
        });
        rows.collect()
    });
    Ok(Settings { aliases, ..Settings::default() })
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
