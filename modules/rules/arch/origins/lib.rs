//! `origins`: where what is needed may be taken from: the `registry` packages are published in, a
//! `directory` beside, or an `address` elsewhere, as a repository.
//!
//! ```kdl
//! origins "registry" "directory"
//! ```

use kit::{Allowed, Config, Dependency, Project, Result, Source};

const ALL: [&str; 3] = ["registry", "directory", "address"];

fn check(config: &Config, project: &Project) -> Result {
    let mut allowed = Allowed::from(config.words()?);
    if let Some(odd) = allowed.names.iter().find(|origin| !ALL.contains(&origin.as_str())) {
        return Err(format!("`{odd}` is no origin: {}", ALL.join(", ")));
    }
    let mut found = Vec::new();
    for (path, one) in project.files.iter().flat_map(|path| taken(project, path)) {
        let Some((origin, place)) = place(&one.source) else { continue };
        if !allowed.has(|allowed| allowed == origin) {
            let message = format!("takes `{}` from {place}", one.package);
            let hint = format!("from here: {}", allowed.listed());
            found.push(kit::finding(path, one.line, message).hint(hint));
        }
    }
    found.extend(allowed.idle());
    Ok(found)
}

/// What the manifest at `path` takes, for itself or instead of something.
fn taken<'a>(project: &Project, path: &'a str) -> impl Iterator<Item = (&'a str, Dependency)> {
    let all = [project.packages.dependencies(path), project.packages.replacements(path)].concat();
    all.into_iter().map(move |one| (path, one))
}

/// What the spec calls `source`, and how to say where that is; nothing when it is not known.
fn place(source: &Source) -> Option<(&'static str, &str)> {
    match source {
        Source::Registry => Some((ALL[0], "the registry")),
        Source::Directory(path) => Some((ALL[1], path)),
        Source::Address(address) => Some((ALL[2], address)),
        // Nothing above says where: that is what is wrong, whatever is allowed.
        Source::Inherited(_) => Some(("", "a manifest above, which does not say")),
        Source::Project | Source::Together | Source::Unknown => None,
    }
}

kit::rule!(check);
