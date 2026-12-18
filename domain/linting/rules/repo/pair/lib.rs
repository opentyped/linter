//! `pair`: for each file that is the first, there is the second, with the same in place of `*`.
//!
//! ```kdl
//! pair "migrations/*.up.sql" "migrations/*.down.sql" hint="say how to undo it"
//! ```
//!
//! `*` is one name, or part of one. The other may be a file that is ignored.

use sdk::{Config, File, Finding, Path, Place, Project, Verdict};

fn check(config: &Config, place: &Place, project: &Project) -> Verdict {
    let (words, hint) = (config.words()?, config.prop::<Option<String>>("hint")?);
    let [one, other] = words.as_slice() else {
        return Err("`pair` takes a path, and the path of what belongs to it".into());
    };
    let Some((start, end)) = one.split_once('*').filter(|(_, end)| !end.contains('*')) else {
        return Err(format!("`{one}` has not one `*`").into());
    };
    if !other.contains('*') {
        return Err(format!("`{other}` has no `*`, and is the same for all").into());
    }
    let name = |file: File| {
        let name = file.path.text().strip_prefix(start)?.strip_suffix(end)?;
        Some(name.to_owned()).filter(|name| !name.is_empty() && !name.contains('/'))
    };
    let named =
        place.files.iter().filter_map(|path| Some((project.file(path), name(project.file(path))?)));
    let named: Vec<(File, String)> = named.collect();
    if named.is_empty() {
        return Ok(vec![Finding::unmatched(one)]);
    }
    let pairs = named.into_iter().map(|(file, name)| (file, other.replace('*', &name)));
    let alone = pairs.filter(|(_, other)| !project.file(&Path::from(other.as_str())).exists());
    let tell = |(file, other): (File, String)| {
        Finding::at(file.path, None, format!("has no `{other}`")).hinted(hint.clone())
    };
    Ok(alone.map(tell).collect())
}

sdk::rule!(check);
