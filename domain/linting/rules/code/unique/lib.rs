//! `unique`: in one package, one name is one type: who reads `Package` need not ask which.
//!
//! ```kdl
//! unique "struct|enum|class"
//! ```

use std::collections::BTreeMap;

use kit::{Config, Project, Result};

fn check(config: &Config, project: &Project) -> Result {
    let kinds = project.kinds(config.word()?)?;
    let mut first: BTreeMap<(String, String), (&String, u32)> = BTreeMap::new();
    let mut found = Vec::new();
    for path in &project.sources {
        // What no manifest has is together in what is checked.
        let package = project.packages.of(path).map(|package| package.manifest).unwrap_or_default();
        let nodes = kit::code::nodes(path).into_iter();
        for node in nodes.filter(|node| word::matches(&kinds, node.kind.word())) {
            let key = (package.clone(), node.name.clone());
            let (there, line) = *first.entry(key).or_insert((path, node.line));
            if (there, line) == (path, node.line) {
                continue;
            }
            let message = format!("`{}` is in {there} too", node.name);
            found.push(
                kit::finding(path, node.line, message)
                    .hint("name each for what it is, or make them one"),
            );
        }
    }
    Ok(found)
}

kit::rule!(check);
