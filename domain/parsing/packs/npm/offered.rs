//! What a package has for others: <https://nodejs.org/api/packages.html#package-entry-points>.

use pack::{Entry, json::Value};

/// `exports`, or else what `types` and `main` say. Where there are `exports`, nothing else of the
/// package is to be had.
pub(crate) fn entries(document: Value) -> Vec<Entry> {
    let entry = |name: &str, path: &str| Entry { name: name.to_owned(), path: path.to_owned() };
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

/// Gives `take` every text in `value`: under conditions, one name has several files. What says the
/// types of what is there comes first, as `tsc` has it.
pub(crate) fn leaves(value: Value, take: &mut impl FnMut(&str)) {
    if let Some(text) = value.text() {
        take(text);
    }
    let is_types = |(key, _): &(pack::Key, Value)| key.name.starts_with("types");
    let (types, rest): (Vec<_>, Vec<_>) = value.entries().partition(is_types);
    types.into_iter().chain(rest).for_each(|(_, one)| leaves(one, take));
    value.items().for_each(|one| leaves(one, take));
}
