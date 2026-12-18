//! `pair`: for each file that is the first, there is the second, with the same in place of `*`.
//!
//! ```kdl
//! pair "migrations/*.up.sql" "migrations/*.down.sql" hint="say how to undo it"
//! ```
//!
//! `*` is one name, or part of one. The other may be a file that is ignored.

use sdk::{Finding, Path, Place, Programs, Repository, Setting, Verdict};

fn check(setting: &Setting, place: &Place, repository: &Repository, _: &Programs) -> Verdict {
    let (words, hint) = (setting.texts()?, setting.property::<Option<String>>("hint")?);
    let [one, other] = words.as_slice() else {
        return Err("`pair` takes a path, and the path of what belongs to it".into());
    };
    let Some((start, end)) = one.split_once('*').filter(|(_, end)| !end.contains('*')) else {
        return Err(format!("`{one}` has not one `*`").into());
    };
    if !other.contains('*') {
        return Err(format!("`{other}` has no `*`, and is the same for all").into());
    }
    let name = |path: &Path| {
        let name = path.text().strip_prefix(start)?.strip_suffix(end)?;
        Some(name.to_owned()).filter(|name| !name.is_empty() && !name.contains('/'))
    };
    let named = place.files.iter().filter_map(|path| Some((path, name(path)?)));
    let named: Vec<(&Path, String)> = named.collect();
    if named.is_empty() {
        return Ok(vec![Finding::unmatched(one)]);
    }
    let pairs = named.into_iter().map(|(path, name)| (path, other.replace('*', &name)));
    let alone = pairs.filter(|(_, other)| !repository.file(&Path::from(other.as_str())).exists);
    let tell = |(path, other): (&Path, String)| {
        Finding::at(path, None, format!("has no `{other}`")).hinted(hint.clone())
    };
    Ok(alone.map(tell).collect())
}

sdk::rule!(check);
