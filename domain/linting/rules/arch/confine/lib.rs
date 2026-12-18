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
    Allowed, Config, File, Finding, Instance, Layer, Line, Pattern, Place, Project, Verdict,
};

fn check(config: &Config, place: &Place, project: &Project) -> Verdict {
    let globs = Pattern::from(config.words()?);
    let hint: Option<String> = config.prop("hint")?;
    let [to] = config.children() else { return Err(SHAPE.into()) };
    let layers = Allowed::from(to.words()?);
    if globs.is_empty() || to.name != "to" || layers.names.is_empty() {
        return Err(SHAPE.into());
    }
    if let Some(odd) =
        layers.names.iter().find(|layer| !place.inside.contains(&Layer::from(layer.as_str())))
    {
        return Err(format!("there is no layer `{odd}` here").into());
    }
    let mut found = Vec::new();
    for path in &place.files {
        let file = project.file(path);
        let uses = uses(project, file, &globs);
        let places = file.places();
        let inside = places.get(place.layer.depth()..).unwrap_or_default();
        if uses.is_empty() || layers.has(|layer| Instance::are_in(inside, layer)) {
            continue;
        }
        found.extend(uses.into_iter().map(|(line, text)| {
            let message = format!("uses {text}: only {} may", layers.listed());
            Finding::at(file.path, line, message).hinted(hint.clone())
        }));
    }
    Ok(found)
}

const SHAPE: &str = "confine \"<what>\"… { to \"<layer>\"… }";

/// What `file` uses that one of `globs` is, each once, where it first does.
fn uses(project: &Project, file: File, globs: &Pattern) -> Vec<(Line, String)> {
    let mut told = BTreeSet::new();
    let confined = project.code(file.path).references().into_iter().filter(|reference| {
        globs.naming(reference).is_some() && told.insert(reference.name.text().to_owned())
    });
    confined.map(|reference| (reference.line, reference.to_string())).collect()
}

sdk::rule!(check);
