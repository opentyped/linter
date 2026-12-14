//! `uses`: the layers this one may depend on, itself when its instances may use each other.
//!
//! ```kdl
//! layer "sdk" "sdk/*" { uses "sdk" "packages" }
//! ```
//!
//! Two files are judged where their layers part: inside `apps/server`, `api` may not use
//! what `server` may not, but that is for `server`'s own `uses` to say.

use std::collections::HashSet;

use kit::{Config, Finding, Place, Project, Reference, Result, Rule, Target};

struct Uses;

impl Rule for Uses {
    fn check(config: &Config, project: &Project) -> Result {
        let allowed = config.words()?;
        let layer = project.layers.last().ok_or("`uses` belongs in a layer")?;
        order(&allowed, layer, &project.beside)?;
        let hint = match allowed.as_slice() {
            [] => format!("`{layer}` may use no other layer"),
            some => format!("`{layer}` may use {}", some.join(", ")),
        };
        let (mut found, mut needed) = (Vec::new(), HashSet::new());
        for path in &project.files {
            // A file is told once of each thing it should not use.
            let mut told = HashSet::new();
            for (place, reference) in used(project, path) {
                needed.insert(place.layer.clone());
                if allowed.contains(&place.layer) || !told.insert(place.instance.clone()) {
                    continue;
                }
                let message = format!("`{layer}` uses `{}`: `{}`", place.layer, reference.text);
                let wrong = kit::finding(path, reference.line, message);
                found.push(Finding { hint: Some(hint.clone()), ..wrong });
            }
        }
        let idle = allowed.iter().filter(|name| !needed.contains(*name));
        found.extend(idle.map(|name| kit::idle(name)));
        Ok(found)
    }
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

/// What `path` names in other layers beside its own, or in others of its own.
fn used(project: &Project, path: &str) -> Vec<(Place, Reference)> {
    let (here, depth) = (project.places(path), project.layers.len() - 1);
    let other = |reference: Reference| {
        let Target::File(to) = &reference.target else { return None };
        let there = project.places(to);
        let same = |at: usize| there.get(at).map(|it| &it.instance) == Some(&here[at].instance);
        let place = there.get(depth).filter(|_| (0..depth).all(same) && !same(depth))?;
        Some((place.clone(), reference))
    };
    project.references(path).into_iter().filter_map(other).collect()
}

kit::rule!(Uses);
