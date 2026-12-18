//! `origins`: where what is needed may be taken from: the `registry` packages are published in, a
//! `directory` beside, or an `address` elsewhere, as a repository.
//!
//! ```kdl
//! origins "registry" "directory"
//! ```

use sdk::{Allowed, Config, Dependency, File, Finding, Line, Place, Project, Source, Verdict};

const ALL: [&str; 3] = ["registry", "directory", "address"];

fn check(config: &Config, place: &Place, project: &Project) -> Verdict {
    let allowed = Allowed::from(config.words()?);
    if let Some(odd) = allowed.names.iter().find(|origin| !ALL.contains(&origin.as_str())) {
        return Err(format!("`{odd}` is no origin: {}", ALL.join(", ")).into());
    }
    let mut found = Vec::new();
    for (file, one) in place.files.iter().flat_map(|path| taken(project.file(path))) {
        let Some((origin, place)) = origin(&one.source) else { continue };
        if !allowed.has(|allowed| allowed == origin) {
            let message = format!("takes `{}` from {place}", one.package);
            let hint = format!("from here: {}", allowed.listed());
            found.push(Finding::at(file.path, Line::from(one.line), message).hint(hint));
        }
    }
    Ok(found)
}

/// What the manifest `file` takes, for itself or instead of something.
fn taken(file: File) -> impl Iterator<Item = (File, Dependency)> {
    let all = [file.manifest().dependencies(), file.manifest().replacements()].concat();
    all.into_iter().map(move |one| (file, one))
}

/// What the spec calls `source`, and how to say where that is; nothing when it is not known.
fn origin(source: &Source) -> Option<(&'static str, &str)> {
    match source {
        Source::Registry => Some((ALL[0], "the registry")),
        Source::Directory(path) => Some((ALL[1], path)),
        Source::Address(address) => Some((ALL[2], address)),
        // Nothing above says where: that is what is wrong, whatever is allowed.
        Source::Inherited(_) => Some(("", "a manifest above, which does not say")),
        Source::Project | Source::Together | Source::Unknown => None,
    }
}

sdk::rule!(check);
