//! What a package has for others: <https://nodejs.org/api/packages.html#package-entry-points>.

use pack::{
    Entry,
    json::{self, ObjectProp, Value, said},
};

/// `exports`, or else what `types` and `main` say. Where there are `exports`, nothing else of the
/// package is to be had.
pub(crate) fn entries<'a>(text: &'a str, document: &'a Value<'a>) -> Vec<Entry> {
    let entry = |name: &str, path: &str| Entry { name: name.to_owned(), path: path.to_owned() };
    let Some(exports) = json::get(document, "exports") else {
        let whole = ["types", "typings", "main"].into_iter();
        return whole.filter_map(|key| Some(entry("", said(document, key)?))).collect();
    };
    let itself = json::rows(text, exports).all(|(name, ..)| !name.starts_with('.'));
    let named: Vec<(String, &Value)> = if itself {
        vec![(String::new(), exports)]
    } else {
        let own = |name: &str| name.trim_start_matches('.').trim_start_matches('/').to_owned();
        json::rows(text, exports).map(|(name, _, value)| (own(name), value)).collect()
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
pub(crate) fn leaves(value: &Value, take: &mut impl FnMut(&str)) {
    match value {
        Value::StringLit(text) => take(&text.value),
        Value::Object(all) => {
            let is_types = |one: &&ObjectProp| one.name.as_str().starts_with("types");
            let (types, rest): (Vec<_>, Vec<_>) = all.properties.iter().partition(is_types);
            types.into_iter().chain(rest).for_each(|one| leaves(&one.value, take));
        }
        Value::Array(all) => all.elements.iter().for_each(|one| leaves(one, take)),
        _ => {}
    }
}
