//! `origins`: restrict where manifests can get dependencies and their replacements.
//!
//! ```kdl
//! origins "registry" "directory"
//! ```
//!
//! List the allowed sources. Use `registry` for published packages, `directory` for local paths and
//! `address` for remote repositories or files. The check follows inherited dependencies and reports
//! missing workspace definitions even if you allow all three sources. It skips other sources it
//! cannot identify.

use sdk::{Context, Finding, Verdict, dependency::Source};

const REGISTRY: &str = "registry";
const DIRECTORY: &str = "directory";
const ADDRESS: &str = "address";
const ALL: [&str; 3] = [REGISTRY, DIRECTORY, ADDRESS];

fn check(ctx: &Context) -> Verdict {
    let Context { setting, area, repository, .. } = ctx;
    let allowed = setting.texts()?;
    if let Some(odd) = allowed.iter().find(|origin| !ALL.contains(&origin.as_str())) {
        return Err(format!("`{odd}` is no origin: {}", ALL.join(", ")).into());
    }
    let mut found = Vec::new();
    for path in &area.files {
        let manifest = repository.manifest(path);
        let dependencies = manifest.dependencies().into_iter().chain(manifest.replacements());
        for dependency in dependencies {
            let Some(place) = denied_origin(&dependency.source, &allowed) else { continue };
            let message = format!("takes `{}` from {place}", dependency.name);
            let hint = format!("from here: {}", allowed.join(", "));
            found.push(Finding::at(path, dependency.line, message).hint(hint));
        }
    }
    Ok(found)
}

/// Report a known missing definition even when all three origins are allowed.
fn denied_origin<'a>(source: &'a Source, allowed: &[String]) -> Option<&'a str> {
    let (kind, place) = match source {
        Source::Registry => (REGISTRY, "the registry"),
        Source::Directory(path) => (DIRECTORY, path.text()),
        Source::Address(address) => (ADDRESS, address.as_str()),
        Source::Inherited => return Some("a manifest above, which does not say"),
        Source::Other => return None,
    };
    (!allowed.iter().any(|origin| origin == kind)).then_some(place)
}

sdk::rule!(check);
