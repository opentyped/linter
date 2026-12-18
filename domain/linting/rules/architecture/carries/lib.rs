//! `carries`: the packages from outside that the manifests here may bring with them, through others
//! of the project too. What only builds or tests them is not brought. An option of another is
//! left out: whether it is on, the features of all who take it decide, and they are not followed.
//!
//! ```kdl
//! carries "serde" "serde_json"
//! ```

use std::collections::BTreeSet;

use sdk::{
    Area, Finding, Line, Path, Programs, Repository, Setting, Verdict,
    dependency::{Purpose, Source},
    name::Pattern,
};

/// How a manifest comes to need a package: the line of it that starts the way, and the packages of the project the
/// way goes through.
struct Way {
    line: Option<Line>,
    through: Vec<String>,
}

fn check(setting: &Setting, area: &Area, repository: &Repository, _: &Programs) -> Verdict {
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
