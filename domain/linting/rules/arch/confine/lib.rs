//! `confine`: what only some layers may use, and nothing else may: running programs, the network,
//! the environment.
//!
//! ```kdl
//! confine "std::process::Command" "subprocess" "exec" hint="ask the runtime" { to "runtime/host" }
//! ```
//!
//! It is about every layer but those: a new one starts without. What is confined is named as in
//! `deny`, or is a function the language has for everyone, by its name: PHP's `exec`, `eval`. In
//! a layer, it is about what is in that layer, and `to` names layers inside it.

use std::collections::BTreeSet;

use sdk::{
    Finding, Layer, Line, Path, Place, Programs, Repository, Setting, Verdict, reference::Pattern,
};

fn check(setting: &Setting, place: &Place, repository: &Repository, _: &Programs) -> Verdict {
    let globs = Pattern::from(setting.texts()?);
    let hint: Option<String> = setting.property("hint")?;
    let [to] = setting.inside() else { return Err(SHAPE.into()) };
    let words = to.texts()?;
    let layers: Vec<Layer> = words.iter().map(|word| Layer::from(word.as_str())).collect();
    if globs.is_empty() || to.name() != "to" || layers.is_empty() {
        return Err(SHAPE.into());
    }
    if let Some(odd) = layers.iter().find(|layer| !place.inside.contains(layer)) {
        return Err(format!("there is no layer `{odd}` here").into());
    }
    let mut found = Vec::new();
    for path in &place.files {
        let uses = uses(repository, path, &globs);
        let inside = Layer::from(&repository.file(path).instances).below(place.layer.depth());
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
