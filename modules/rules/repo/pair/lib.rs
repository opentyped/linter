//! `pair`: for each file that is the first, there is the second, with the same in place of `*`.
//!
//! ```kdl
//! pair "migrations/*.up.sql" "migrations/*.down.sql" hint="say how to undo it"
//! ```
//!
//! `*` is one name, or part of one. The other may be a file that is ignored.

use kit::{Config, Project, Result};

fn check(config: &Config, project: &Project) -> Result {
    let (words, hint) = (config.words()?, config.prop::<Option<String>>("hint")?);
    let [one, other] = words.as_slice() else {
        return Err("`pair` takes a path, and the path of what belongs to it".to_owned());
    };
    let Some((start, end)) = one.split_once('*').filter(|(_, end)| !end.contains('*')) else {
        return Err(format!("`{one}` has not one `*`"));
    };
    if !other.contains('*') {
        return Err(format!("`{other}` has no `*`, and is the same for all"));
    }
    let name = |path: &String| {
        let name = path.strip_prefix(start)?.strip_suffix(end)?;
        Some(name.to_owned()).filter(|name| !name.is_empty() && !name.contains('/'))
    };
    let named = project.files.iter().filter_map(|path| Some((path, name(path)?)));
    let named: Vec<(&String, String)> = named.collect();
    if named.is_empty() {
        return Ok(vec![kit::nowhere(one)]);
    }
    let pairs = named.into_iter().map(|(path, name)| (path, other.replace('*', &name)));
    let alone = pairs.filter(|(_, other)| !project.exists(other));
    let tell = |(path, other): (&String, String)| {
        kit::finding(path, None, format!("has no `{other}`")).hinted(hint.clone())
    };
    Ok(alone.map(tell).collect())
}

kit::rule!(check);
