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

use kit::{Allowed, Config, Place, Project, Result};

fn check(config: &Config, project: &Project) -> Result {
    let globs = config.words()?;
    let hint: Option<String> = config.prop("hint")?;
    let [to] = config.children() else { return Err(SHAPE.to_owned()) };
    let mut layers = Allowed::from(to.words()?);
    if globs.is_empty() || to.name != "to" || layers.names.is_empty() {
        return Err(SHAPE.to_owned());
    }
    if let Some(odd) = layers.names.iter().find(|layer| !project.within.contains(layer)) {
        return Err(format!("there is no layer `{odd}` here"));
    }
    let mut found = Vec::new();
    for path in &project.files {
        let uses = uses(project, path, &globs);
        let places = project.places(path);
        let inside = places.get(project.layers.len()..).unwrap_or_default();
        if uses.is_empty() || layers.has(|layer| Place::are_in(inside, layer)) {
            continue;
        }
        found.extend(uses.into_iter().map(|(line, text)| {
            let message = format!("uses {text}: only {} may", layers.listed());
            kit::finding(path, line, message).hinted(hint.clone())
        }));
    }
    found.extend(layers.idle());
    Ok(found)
}

const SHAPE: &str = "confine \"<what>\"… { to \"<layer>\"… }";

/// What `path` uses that one of `globs` is, each once, where it first does.
fn uses(project: &Project, path: &str, globs: &[String]) -> Vec<(u32, String)> {
    let mut told = BTreeSet::new();
    let confined = project.references(path).into_iter().filter(|reference| {
        // `exec` may be the project's own.
        let is = !reference.is_own() && globs.iter().any(|glob| reference.names(glob));
        is && told.insert(reference.name.text.clone())
    });
    confined.map(|reference| (reference.line, reference.said())).collect()
}

kit::rule!(check);
