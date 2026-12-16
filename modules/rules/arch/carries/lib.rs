//! `carries`: the packages from outside that the manifests here may bring with them, through others
//! of the project too. What only builds or tests them is not brought.
//!
//! ```kdl
//! carries "serde" "serde_json"
//! ```

use std::collections::BTreeSet;

use kit::{Allowed, Config, Project, Purpose, Result, Source};

/// What a manifest needs, by way of others: the line that starts it, and the way.
struct Way {
    manifest: String,
    line: u32,
    through: Vec<String>,
}

fn check(config: &Config, project: &Project) -> Result {
    let mut allowed = Allowed::from(config.words()?);
    let mut found = Vec::new();
    let hint = format!("what may be: {}", allowed.listed());
    for path in &project.files {
        let carried = carried(project, path).into_iter();
        let wrong = carried.filter(|(name, _)| !allowed.has(|glob| word::matches(glob, name)));
        found.extend(wrong.map(|(name, way)| {
            let by: Vec<String> = way.through.iter().map(|one| format!("`{one}`")).collect();
            let by =
                if by.is_empty() { String::new() } else { format!(", by {}", by.join(" and ")) };
            kit::finding(path, way.line, format!("carries `{name}`{by}")).hint(&hint)
        }));
    }
    found.extend(allowed.idle());
    Ok(found)
}

/// Each package from outside that the manifest at `path` brings, by the first way there is.
fn carried(project: &Project, path: &str) -> Vec<(String, Way)> {
    let (mut all, mut seen) = (Vec::new(), BTreeSet::from([path.to_owned()]));
    let mut next = vec![Way { manifest: path.to_owned(), line: 0, through: Vec::new() }];
    while let Some(way) = next.pop() {
        let name = way.manifest.rsplit('/').next().unwrap_or_default().to_owned();
        let needed = project.packages.dependencies(&way.manifest).into_iter();
        let used = needed.filter(|one| one.purpose.is_none_or(|it| it == Purpose::Use));
        for one in used {
            let line = if way.line == 0 { one.line } else { way.line };
            let mut through = way.through.clone();
            let Source::Directory(directory) = &one.source else {
                let way = Way { line, manifest: String::new(), through };
                all.extend(seen.insert(format!("{} ", one.package)).then_some((one.package, way)));
                continue;
            };
            let manifest = kit::below(directory, &name);
            through.push(one.package);
            next.extend(seen.insert(manifest.clone()).then_some(Way { manifest, line, through }));
        }
    }
    all
}

kit::rule!(check);
