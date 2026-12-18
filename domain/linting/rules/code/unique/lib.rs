//! `unique`: in one package, one name is one type: who reads `Package` need not ask which.
//!
//! ```kdl
//! unique "struct|enum|class"
//! ```

use std::collections::BTreeMap;

use sdk::{Config, Finding, Kinds, Line, Path, Place, Project, Verdict};

fn check(config: &Config, place: &Place, project: &Project) -> Verdict {
    let kinds: Kinds = config.word()?.parse()?;
    project.languages().admit(&kinds, place)?;
    let mut first: BTreeMap<(String, String), (&Path, Line)> = BTreeMap::new();
    let mut found = Vec::new();
    for path in &place.code {
        let file = project.file(path);
        // What no manifest has is together in what is checked.
        let package = file.package().map(|package| package.manifest).unwrap_or_default();
        let nodes = project.code(file.path).declarations().into_iter();
        for node in nodes.filter(|node| kinds.has(node.symbol.kind)) {
            let key = (package.clone(), node.symbol.name.clone());
            let (there, line) = *first.entry(key).or_insert((file.path, node.span.first));
            if (there, line) == (file.path, node.span.first) {
                continue;
            }
            let message = format!("`{}` is in {there} too", node.symbol.name);
            found.push(
                Finding::at(file.path, node.span.first, message)
                    .hint("name each for what it is, or make them one"),
            );
        }
    }
    Ok(found)
}

sdk::rule!(check);
