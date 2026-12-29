//! `vague`: flag generic words in directory, file, module, type and function names.
//!
//! ```kdl
//! vague "util" "utils" "core" "shared" hint="name what it does"
//! ```
//!
//! List each banned word in lowercase. `core` matches `CoreData`, `core_data` and `core/` but
//! leaves `score` alone. List `util` and `utils` separately to catch both.
//!
//! The check skips final file extensions, test declarations, fields, enum members, variables and
//! constants. Replace vague names with ones that describe the code’s purpose.

use std::collections::BTreeSet;

use relative_path::RelativePath;

use sdk::{Context, Declaration, Finding, Line, Path, Verdict, declaration::Kind};

fn check(ctx: &Context) -> Verdict {
    let Context { setting, area, repository, .. } = ctx;
    let words = setting.texts()?;
    let hint: Option<String> = setting.property("hint")?;
    if words.is_empty() {
        return Err("`vague` takes the words that say nothing".into());
    }
    if let Some(odd) = words.iter().find(|word| text::words(word) != [word.as_str()]) {
        return Err(format!("`{odd}` is not one word in lower case").into());
    }
    let vague = |name: &str| text::words(name).into_iter().find(|word| words.contains(word));
    let tell = |path: &Path, line: Option<Line>, name: &str, word: &str| {
        let message = format!("`{name}` is called `{word}`, which says nothing of it");
        Finding::at(path, line, message).hinted(hint.clone())
    };
    let mut found = Vec::new();
    let paths = area.files.iter().flat_map(|path| parts(&area.instances, path.text()));
    for path in paths.collect::<BTreeSet<_>>() {
        let name = path.rsplit('/').next().unwrap_or_default();
        // What a file ends in says its format.
        let stem = name.rsplit_once('.').filter(|_| area.files.iter().any(|it| it.text() == path));
        let stem = stem.map_or(name, |(stem, _)| stem);
        found.extend(vague(stem).map(|word| tell(&Path::from(path), None, name, &word)));
    }
    for path in &area.sources {
        let declarations = repository.code(path).declarations().into_iter().filter(is_named);
        found.extend(declarations.filter_map(|declaration| {
            Some(tell(
                path,
                Some(declaration.span.first),
                &declaration.symbol.name,
                &vague(&declaration.symbol.name)?,
            ))
        }));
    }
    Ok(found)
}

/// `path` and every directory it is in that is of the layer, whose `instances` these are: what is above is not called
/// here.
fn parts<'a>(instances: &'a [Path], path: &'a str) -> impl Iterator<Item = &'a str> {
    let within =
        instances.iter().filter(|instance| RelativePath::new(path).starts_with(instance.text()));
    let start = within.map(|instance| instance.text().len()).max().unwrap_or_default();
    let parts = RelativePath::new(path).ancestors().map(RelativePath::as_str);
    parts.filter(move |part| !part.is_empty() && part.len() >= start)
}

/// Whether `declaration` is called what its author chose, and others call it. A file is told by its
/// path, an `impl` is called as its type.
fn is_named(declaration: &Declaration) -> bool {
    !matches!(
        declaration.symbol.kind,
        Kind::File | Kind::Impl | Kind::Field | Kind::EnumMember | Kind::Constant | Kind::Variable
    )
}

sdk::rule!(check);

#[cfg(test)]
mod tests {
    use sdk::Path;

    use super::parts;

    #[test]
    fn a_path_is_in_an_instance_by_its_directories() {
        let instances = [Path::from("a"), Path::from("a/b")];
        let all: Vec<&str> = parts(&instances, "a/bc/d.rs").collect();
        assert_eq!(all, ["a/bc/d.rs", "a/bc", "a"]);
        assert_eq!(parts(&[Path::default()], "a/b").collect::<Vec<_>>(), ["a/b", "a"]);
    }
}
