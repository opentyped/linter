//! `origins`: where what is needed may be taken from: the `registry` packages are published in, a
//! `directory` beside, or an `address` elsewhere, as a repository.
//!
//! ```kdl
//! origins "registry" "directory"
//! ```

use sdk::{Config, Dependency, Finding, Path, Place, Programs, Repository, Verdict, dependency};

const ALL: [&str; 3] = ["registry", "directory", "address"];

fn check(config: &Config, place: &Place, repository: &Repository, _: &Programs) -> Verdict {
    let allowed = config.texts()?;
    if let Some(odd) = allowed.iter().find(|origin| !ALL.contains(&origin.as_str())) {
        return Err(format!("`{odd}` is no origin: {}", ALL.join(", ")).into());
    }
    let mut found = Vec::new();
    for (path, one) in place.files.iter().flat_map(|path| taken(repository, path)) {
        let Some((origin, place)) = origin(&one.source) else { continue };
        if !allowed.iter().any(|allowed| allowed == origin) {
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

/// What the spec calls `source`, and how to say where that is; nothing when it is not known.
fn origin(source: &dependency::Source) -> Option<(&'static str, &str)> {
    match source {
        dependency::Source::Registry => Some((ALL[0], "the registry")),
        dependency::Source::Directory(path) => Some((ALL[1], path.text())),
        dependency::Source::Address(address) => Some((ALL[2], address)),
        // Nothing above says where: that is what is wrong, whatever is allowed.
        dependency::Source::Inherited(_) => Some(("", "a manifest above, which does not say")),
        dependency::Source::Project
        | dependency::Source::Workspace
        | dependency::Source::Unknown => None,
    }
}

sdk::rule!(check);
