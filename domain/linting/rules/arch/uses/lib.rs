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

use sdk::{
    Allowed, Config, File, Finding, Instance, Line, Path, Place, Project, Reference, Refusal,
    Verdict,
};

fn check(config: &Config, place: &Place, project: &Project) -> Verdict {
    let allowed = Allowed::from(config.words()?);
    let layer = place.layer.name().ok_or("`uses` belongs in a layer")?;
    let beside: Vec<String> = place.beside.iter().map(ToString::to_string).collect();
    order(&allowed.names, layer, &beside)?;
    let hint = match allowed.names.as_slice() {
        [] => format!("`{layer}` may use no other layer"),
        _ => format!("`{layer}` may use {}", allowed.listed()),
    };
    let mut found = Vec::new();
    for path in &place.files {
        let file = project.file(path);
        // A file is told once of each thing it should not use.
        let mut told = BTreeSet::new();
        for (all, reference) in used(place, project, file) {
            let place = all[0].last().map(|place| place.instance.clone());
            if is_allowed(&allowed, &all) || !told.insert(place) {
                continue;
            }
            let any: BTreeSet<String> = all.iter().map(|to| format!("`{}`", names(to))).collect();
            let any = any.into_iter().collect::<Vec<_>>().join(" or ");
            let message = format!("`{layer}` uses {any}: `{}`", reference.name.text);
            found.push(Finding::at(file.path, Line::from(reference.line), message).hint(&hint));
        }
    }
    Ok(found)
}

/// Whether one of `all` may be used: what is named may be in any of them.
fn is_allowed(allowed: &Allowed, all: &[Vec<Instance>]) -> bool {
    all.iter().any(|to| allowed.has(|name| Instance::are_in(to, name)))
}

/// Layers are written the most generic first, so what one may use is above it: the spec reads
/// bottom up, and cannot allow a circle.
fn order(allowed: &[String], layer: &str, beside: &[String]) -> Result<(), Refusal> {
    let at = |name: &str| beside.iter().position(|one| one == name);
    for name in allowed {
        if at(name).is_none() {
            return Err(format!("there is no layer `{name}` beside `{layer}`").into());
        }
        if at(name) > at(layer) {
            return Err(format!(
                "`{name}` is written after `{layer}`: a layer uses those before it"
            )
            .into());
        }
    }
    Ok(())
}

fn names(places: &[Instance]) -> String {
    places.iter().map(|place| place.layer.as_str()).collect::<Vec<_>>().join("/")
}

/// What `file` names in other layers beside its own, or in others of its own: the layers it is
/// in from there on, of each file it may be in. Where one of those is no other, it may be that.
fn used(place: &Place, project: &Project, file: File) -> Vec<(Vec<Vec<Instance>>, Reference)> {
    let (here, depth) = (file.places(), place.layer.depth() - 1);
    let other = |to: &String| {
        let there = project.file(&Path::from(to.as_str())).places();
        let same = |at: usize| there.get(at).map(|it| &it.instance) == Some(&here[at].instance);
        there.get(depth).filter(|_| (0..depth).all(same) && !same(depth))?;
        Some(there[depth..].to_vec())
    };
    let all = |reference: Reference| {
        let all: Option<Vec<Vec<Instance>>> = reference.target.files().iter().map(other).collect();
        all.filter(|all| !all.is_empty()).map(|all| (all, reference))
    };
    file.references().into_iter().filter_map(all).collect()
}

sdk::rule!(check);
