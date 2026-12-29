//! `uses`: restrict dependencies between sibling layers and between instances of the same layer.
//!
//! ```kdl
//! layer "sdk" "sdk/*" { uses "sdk" "packages" }
//! layer "rules" "rules/*" { uses "runtime/kit" }
//! ```
//!
//! List allowed siblings declared earlier in the spec. `runtime` allows the entire layer, while
//! `runtime/kit` allows only that sublayer and its descendants. Include the current layer’s name to
//! let its instances use each other. With no arguments, `uses` blocks both kinds of dependency.
//!
//! The rule checks code and manifest references where the two layer paths first diverge. For
//! example, `apps` controls access from `apps/server/api` to `packages`. The nested `api` layer
//! controls access to its siblings inside `server`.

use std::collections::BTreeSet;

use sdk::{Area, Context, Finding, Layer, Path, Reference, Refusal, Repository, Verdict};

/// Where a name leads, in another instance beside the file's own: the layers from there on, and the innermost
/// instance.
type There = (Layer, Path);

fn check(ctx: &Context) -> Verdict {
    let Context { setting, area, repository, .. } = ctx;
    let allowed = setting.texts()?;
    let layer = area.layer.name().ok_or("`uses` belongs in a layer")?;
    let beside: Vec<String> = area.beside.iter().map(ToString::to_string).collect();
    order(&allowed, layer, &beside)?;
    let hint = match allowed.as_slice() {
        [] => format!("`{layer}` may use no other layer"),
        _ => format!("`{layer}` may use {}", allowed.join(", ")),
    };
    let allowed: Vec<Layer> = allowed.iter().map(|name| Layer::from(name.as_str())).collect();
    let mut found = Vec::new();
    for path in &area.files {
        // A file is told once of each thing it should not use.
        let mut told = BTreeSet::new();
        for (all, reference) in used(area, repository, path) {
            if may(&allowed, &all) || !told.insert(all[0].1.clone()) {
                continue;
            }
            let any: BTreeSet<String> = all.iter().map(|(to, _)| format!("`{to}`")).collect();
            let any = any.into_iter().collect::<Vec<_>>().join(" or ");
            let message = format!("`{layer}` uses {any}: `{}`", reference.name.text());
            found.push(Finding::at(path, reference.line, message).hint(&hint));
        }
    }
    Ok(found)
}

/// Whether one of `all` may be used: what is named may be in any of them.
fn may(allowed: &[Layer], all: &[There]) -> bool {
    all.iter().any(|(to, _)| allowed.iter().any(|layer| layer.contains(to)))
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

/// What the file at `path` names in other layers beside its own, or in others of its own: where each file
/// it may be in is. Where one of those is no other, it may be that.
fn used(area: &Area, repository: &Repository, path: &Path) -> Vec<(Vec<There>, Reference)> {
    let (here, depth) = (repository.file(path).instances, area.layer.depth() - 1);
    let other = |to: &Path| {
        let there = repository.file(to).instances;
        let same = |at: usize| there.get(at).map(|it| &it.path) == Some(&here[at].path);
        there.get(depth).filter(|_| (0..depth).all(same) && !same(depth))?;
        Some((there.layer().below(depth), there.innermost()?.path.clone()))
    };
    let all = |reference: Reference| {
        let all: Option<Vec<There>> = reference.target.files().iter().map(other).collect();
        all.filter(|all| !all.is_empty()).map(|all| (all, reference))
    };
    repository.code(path).references().into_iter().filter_map(all).collect()
}

sdk::rule!(check);
