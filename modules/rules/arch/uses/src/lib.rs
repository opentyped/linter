//! `uses`: the layers this one may depend on, itself when its instances may use each other.
//!
//! ```kdl
//! layer "sdk" "sdk/*" { uses "sdk" "packages" }
//! layer "rules" "rules/*" { uses "runtime/kit" }
//! ```
//!
//! `runtime/kit` is the layer `kit` inside `runtime`, and nothing else in it: what `runtime`
//! is for others.
//!
//! Two files are judged where their layers part: inside `apps/server`, `api` may not use
//! what `server` may not, but that is for `server`'s own `uses` to say.

use std::collections::BTreeSet;

use kit::{Allowed, Config, Place, Project, Reference, Result, Target};

fn check(config: &Config, project: &Project) -> Result {
    let mut allowed = Allowed::from(config.words()?);
    let layer = project.layers.last().ok_or("`uses` belongs in a layer")?;
    order(&allowed.names, layer, &project.beside)?;
    let hint = match allowed.names.as_slice() {
        [] => format!("`{layer}` may use no other layer"),
        _ => format!("`{layer}` may use {}", allowed.listed()),
    };
    let mut found = Vec::new();
    for path in &project.files {
        // A file is told once of each thing it should not use.
        let mut told = BTreeSet::new();
        let wrong = used(project, path).into_iter().filter(|(to, _)| {
            let place = to.last().map(|place| place.instance.clone());
            !allowed.has(|name| Place::are_in(to, name)) && told.insert(place)
        });
        found.extend(wrong.map(|(to, reference)| {
            let message = format!("`{layer}` uses `{}`: `{}`", names(&to), reference.name.text);
            kit::finding(path, reference.line, message).hint(&hint)
        }));
    }
    found.extend(allowed.idle());
    Ok(found)
}

/// Layers are written the most generic first, so what one may use is above it: the spec reads
/// bottom up, and cannot allow a circle.
fn order(allowed: &[String], layer: &str, beside: &[String]) -> Result<()> {
    let at = |name: &str| beside.iter().position(|one| one == name);
    for name in allowed {
        if at(name).is_none() {
            return Err(format!("there is no layer `{name}` beside `{layer}`"));
        }
        if at(name) > at(layer) {
            return Err(format!(
                "`{name}` is written after `{layer}`: a layer uses those before it"
            ));
        }
    }
    Ok(())
}

fn names(places: &[Place]) -> String {
    places.iter().map(|place| place.layer.as_str()).collect::<Vec<_>>().join("/")
}

/// What `path` names in other layers beside its own, or in others of its own: the layers it is
/// in from there on.
fn used(project: &Project, path: &str) -> Vec<(Vec<Place>, Reference)> {
    let (here, depth) = (project.places(path), project.layers.len() - 1);
    let other = |reference: Reference| {
        let Target::File(to) = &reference.target else { return None };
        let there = project.places(to);
        let same = |at: usize| there.get(at).map(|it| &it.instance) == Some(&here[at].instance);
        there.get(depth).filter(|_| (0..depth).all(same) && !same(depth))?;
        Some((there[depth..].to_vec(), reference))
    };
    project.references(path).into_iter().filter_map(other).collect()
}

kit::rule!(check);
