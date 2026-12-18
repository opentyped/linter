//! `unique`: in one package, one name is one type: who reads `Package` need not ask which.
//!
//! ```kdl
//! unique "struct|enum|class"
//! ```

use std::collections::BTreeMap;

use sdk::{Config, Finding, Line, Path, Place, Project, Verdict};

fn check(config: &Config, place: &Place, project: &Project) -> Verdict {
    let kinds = project.kinds(config.word()?, place)?;
    let mut first: BTreeMap<(String, String), (&Path, u32)> = BTreeMap::new();
    let mut found = Vec::new();
    for path in &place.code {
        let file = project.file(path);
        // What no manifest has is together in what is checked.
        let package = file.package().map(|package| package.manifest).unwrap_or_default();
        let nodes = file.declarations().into_iter();
        for node in nodes.filter(|node| word::matches(&kinds, node.kind.word())) {
            let key = (package.clone(), node.name.clone());
            let (there, line) = *first.entry(key).or_insert((file.path, node.line));
            if (there, line) == (file.path, node.line) {
                continue;
            }
            let message = format!("`{}` is in {there} too", node.name);
            found.push(
                Finding::at(file.path, Line::from(node.line), message)
                    .hint("name each for what it is, or make them one"),
            );
        }
    }
    Ok(found)
}

sdk::rule!(check);
