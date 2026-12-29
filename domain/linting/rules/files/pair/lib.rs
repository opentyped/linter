//! `pair`: require a companion file for every file matching the first path pattern.
//!
//! ```kdl
//! pair "migrations/*.up.sql" "migrations/*.down.sql" hint="say how to undo it"
//! ```
//!
//! Use repository-relative paths. The first pattern must match at least one file. Its single `*`
//! captures a nonempty name or part of one, without crossing `/`. The second pattern must contain
//! at least one `*`. Each one reuses the captured text. Ignored files can serve as companions.

use sdk::{Context, Finding, Path, Verdict};

fn check(ctx: &Context) -> Verdict {
    let Context { setting, area, repository, .. } = ctx;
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
    let named = area.files.iter().filter_map(|path| Some((path, name(path)?)));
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
