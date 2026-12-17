//! `carries`: the packages from outside that the manifests here may bring with them, through others
//! of the project too. What only builds or tests them is not brought. An option of another is
//! left out: whether it is on, the features of all who take it decide, and they are not followed.
//!
//! ```kdl
//! carries "serde" "serde_json"
//! ```

use std::{collections::BTreeSet, path::Path};

use sdk::{Allowed, Config, File, Project, Purpose, Result, Source};

/// What a manifest needs, by way of others: the line that starts it, and the way.
struct Way {
    manifest: String,
    line: u32,
    through: Vec<String>,
}

fn check(config: &Config, project: &Project) -> Result {
    let allowed = Allowed::from(config.words()?);
    let mut found = Vec::new();
    let hint = format!("what may be: {}", allowed.listed());
    for file in project.files() {
        let carried = carried(project, file).into_iter();
        let wrong = carried.filter(|(name, _)| !allowed.has(|glob| word::matches(glob, name)));
        found.extend(wrong.map(|(name, way)| {
            let by: Vec<String> = way.through.iter().map(|one| format!("`{one}`")).collect();
            let by =
                if by.is_empty() { String::new() } else { format!(", by {}", by.join(" and ")) };
            file.finding(way.line, format!("carries `{name}`{by}")).hint(&hint)
        }));
    }
    Ok(found)
}

/// Each package from outside that the manifest `file` brings, by the first way there is.
fn carried(project: &Project, file: File) -> Vec<(String, Way)> {
    let (mut all, mut seen) = (Vec::new(), BTreeSet::from([file.path.to_owned()]));
    let mut next = vec![Way { manifest: file.path.to_owned(), line: 0, through: Vec::new() }];
    while let Some(way) = next.pop() {
        let name = way.manifest.rsplit('/').next().unwrap_or_default().to_owned();
        let needed = project.file(&way.manifest).manifest().dependencies().into_iter();
        let used = needed.filter(|one| one.purpose.is_none_or(|it| it == Purpose::Use));
        let used = used.filter(|one| way.through.is_empty() || !one.optional);
        for one in used {
            let line = if way.line == 0 { one.line } else { way.line };
            let mut through = way.through.clone();
            let Source::Directory(directory) = &one.source else {
                let way = Way { line, manifest: String::new(), through };
                all.extend(seen.insert(format!("{} ", one.package)).then_some((one.package, way)));
                continue;
            };
            let manifest = Path::new(directory).join(&name).display().to_string();
            through.push(one.package);
            next.extend(seen.insert(manifest.clone()).then_some(Way { manifest, line, through }));
        }
    }
    all
}

sdk::rule!(check);
