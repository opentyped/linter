//! `origins`: where what is needed may be taken from: the `registry` packages are published in, a
//! `directory` beside, or an `address` elsewhere, as a repository.
//!
//! ```kdl
//! origins "registry" "directory"
//! ```

use sdk::{
    Dependency, Finding, Path, Place, Programs, Repository, Setting, Verdict, dependency::Source,
};

const ALL: [&str; 3] = ["registry", "directory", "address"];

fn check(setting: &Setting, place: &Place, repository: &Repository, _: &Programs) -> Verdict {
    let allowed = setting.texts()?;
    if let Some(odd) = allowed.iter().find(|origin| !ALL.contains(&origin.as_str())) {
        return Err(format!("`{odd}` is no origin: {}", ALL.join(", ")).into());
    }
    let is_allowed = |origin: &str| allowed.iter().any(|allowed| allowed == origin);
    let mut found = Vec::new();
    for (path, one) in place.files.iter().flat_map(|path| taken(repository, path)) {
        let Some((origin, place)) = origin(&one.source) else { continue };
        // Where nothing says the origin, that is what is wrong, whatever is allowed.
        if !origin.is_some_and(is_allowed) {
            let message = format!("takes `{}` from {place}", one.name);
            let hint = format!("from here: {}", allowed.join(", "));
            found.push(Finding::at(path, one.line, message).hint(hint));
        }
    }
    Ok(found)
}

/// What the manifest at `path` takes, for itself or instead of something.
fn taken<'a>(
    repository: &Repository,
    path: &'a Path,
) -> impl Iterator<Item = (&'a Path, Dependency)> {
    let manifest = repository.manifest(path);
    let all = [manifest.dependencies(), manifest.replacements()].concat();
    all.into_iter().map(move |one| (path, one))
}

/// What the spec calls `source`, where that is said, and how to say where it is; nothing when it is not known.
fn origin(source: &Source) -> Option<(Option<&'static str>, &str)> {
    match source {
        Source::Registry => Some((Some(ALL[0]), "the registry")),
        Source::Directory(path) => Some((Some(ALL[1]), path.text())),
        Source::Address(address) => Some((Some(ALL[2]), address)),
        Source::Inherited => Some((None, "a manifest above, which does not say")),
        Source::Other => None,
    }
}

sdk::rule!(check);
