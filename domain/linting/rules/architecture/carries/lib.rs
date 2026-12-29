//! `carries`: restrict the external packages a manifest can pull in directly or through local
//! dependencies.
//!
//! ```kdl
//! carries "serde" "serde_json"
//! ```
//!
//! List allowed package names or globs. The check follows local dependencies and reports each
//! unlisted package once per starting manifest. It skips entries marked for builds, development,
//! peers or indirect use. Optional dependencies count only on the starting manifest because the
//! check does not evaluate feature flags.

use std::collections::BTreeSet;

use sdk::{
    Context, Finding, Line, Path, Repository, Verdict,
    dependency::{Purpose, Source},
    name::Pattern,
};

/// How a manifest comes to need a package: the line of it that starts the way, and the packages of the project the
/// way goes through.
struct Way {
    line: Option<Line>,
    through: Vec<String>,
}

fn check(ctx: &Context) -> Verdict {
    let Context { setting, area, repository, .. } = ctx;
    let allowed = Pattern::from(setting.texts()?);
    let mut found = Vec::new();
    let hint = format!("what may be: {allowed}");
    for path in &area.files {
        let carried = carried(repository, path).into_iter();
        let wrong = carried.filter(|(name, _)| allowed.find(name.as_str()).is_none());
        found.extend(wrong.map(|(name, way)| {
            let by: Vec<String> = way.through.iter().map(|one| format!("`{one}`")).collect();
            let by =
                if by.is_empty() { String::new() } else { format!(", by {}", by.join(" and ")) };
            Finding::at(path, way.line, format!("carries `{name}`{by}")).hint(&hint)
        }));
    }
    Ok(found)
}

/// Each package from outside that the manifest at `path` brings, by the first way there is.
fn carried(repository: &Repository, path: &Path) -> Vec<(String, Way)> {
    let (mut all, mut told, mut seen) =
        (Vec::new(), BTreeSet::new(), BTreeSet::from([path.clone()]));
    let mut next = vec![(path.clone(), Way { line: None, through: Vec::new() })];
    while let Some((manifest, way)) = next.pop() {
        let name = manifest.name().to_owned();
        let needed = repository.manifest(&manifest).dependencies().into_iter();
        let used = needed.filter(|one| matches!(one.purpose, Purpose::Unsaid | Purpose::Use));
        let used = used.filter(|one| way.through.is_empty() || !one.optional);
        for one in used {
            let line = Some(way.line.unwrap_or(one.line));
            let mut through = way.through.clone();
            let Source::Directory(directory) = &one.source else {
                let new = told.insert(one.name.clone());
                all.extend(new.then_some((one.name, Way { line, through })));
                continue;
            };
            let manifest = directory.join(&name);
            through.push(one.name);
            let new = seen.insert(manifest.clone());
            next.extend(new.then_some((manifest, Way { line, through })));
        }
    }
    all
}

sdk::rule!(check);
