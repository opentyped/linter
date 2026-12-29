//! `confine`: allow only designated layers to use specific packages, APIs or built-in functions.
//!
//! ```kdl
//! confine "std::process::Command" "subprocess" "exec" hint="ask the runtime" { to "runtime/host" }
//! ```
//!
//! Use names or globs to match references in code and manifests, including aliases, re-exports and
//! built-ins such as PHP’s `exec`. Test code is skipped.
//!
//! Only layers listed in `to` and their descendants have access. Inside a layer, the rule applies
//! within that layer and `to` names its sublayers. Move restricted operations behind a function in
//! an allowed layer.

use std::collections::BTreeSet;

use sdk::{Context, Finding, Layer, Line, Path, Repository, Verdict, name::Pattern};

fn check(ctx: &Context) -> Verdict {
    let Context { setting, area, repository, .. } = ctx;
    let globs = Pattern::from(setting.texts()?);
    let hint: Option<String> = setting.property("hint")?;
    let [to] = setting.inside() else { return Err(SHAPE.into()) };
    let words = to.texts()?;
    let layers: Vec<Layer> = words.iter().map(|word| Layer::from(word.as_str())).collect();
    if globs.is_empty() || to.name() != "to" || layers.is_empty() {
        return Err(SHAPE.into());
    }
    if let Some(odd) = layers.iter().find(|layer| !area.within.contains(layer)) {
        return Err(format!("there is no layer `{odd}` here").into());
    }
    let mut found = Vec::new();
    for path in &area.files {
        let uses = uses(repository, path, &globs);
        let inside = repository.file(path).instances.layer().below(area.layer.depth());
        if uses.is_empty() || layers.iter().any(|layer| layer.contains(&inside)) {
            continue;
        }
        found.extend(uses.into_iter().map(|(line, text)| {
            let message = format!("uses {text}: only {} may", words.join(", "));
            Finding::at(path, line, message).hinted(hint.clone())
        }));
    }
    Ok(found)
}

const SHAPE: &str = "confine \"<what>\"… { to \"<layer>\"… }";

/// What the file at `path` uses that one of `globs` is, each once, where it first does.
fn uses(repository: &Repository, path: &Path, globs: &Pattern) -> Vec<(Line, String)> {
    let mut told = BTreeSet::new();
    let confined = repository.code(path).references().into_iter().filter(|reference| {
        globs.find(reference).is_some() && told.insert(reference.name.text().to_owned())
    });
    confined.map(|reference| (reference.line, reference.to_string())).collect()
}

sdk::rule!(check);
