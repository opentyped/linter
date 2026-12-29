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

use sdk::{
    Area, Context, Finding, FindingGroups, Layer, Path, Reference, Refusal, Repository, Verdict,
};

/// A reference into one or more sibling layers, grouped by the first target instance.
struct Use {
    index: u32,
    reference: Reference,
    targets: Vec<(Layer, Path)>,
}

impl Use {
    fn allowed(&self, layers: &[Layer]) -> bool {
        self.targets.iter().any(|(to, _)| layers.iter().any(|layer| layer.contains(to)))
    }

    fn finding(&self, path: &Path, layer: &str, hint: &str) -> Finding {
        let names: BTreeSet<_> = self.targets.iter().map(|(to, _)| format!("`{to}`")).collect();
        let any = names.into_iter().collect::<Vec<_>>().join(" or ");
        let message = format!("`{layer}` uses {any}: `{}`", self.reference.name.text());
        Finding::at(path, self.reference.line, message).hint(hint)
    }
}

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
        let mut groups = FindingGroups::new(&mut found);
        for usage in used(area, repository, path) {
            if usage.allowed(&allowed) {
                continue;
            }
            groups.record(usage.targets[0].1.clone(), usage.index, || {
                usage.finding(path, layer, &hint)
            });
        }
    }
    Ok(found)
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

/// Only reject a reference when every possible target crosses this boundary.
fn used(area: &Area, repository: &Repository, path: &Path) -> Vec<Use> {
    let (here, depth) = (repository.file(path).instances, area.layer.depth() - 1);
    let other = |to: &Path| {
        let there = repository.file(to).instances;
        let same = |at: usize| there.get(at).map(|it| &it.path) == Some(&here[at].path);
        there.get(depth).filter(|_| (0..depth).all(same) && !same(depth))?;
        Some((there.layer().below(depth), there.innermost()?.path.clone()))
    };
    let all = |(index, reference): (u32, Reference)| {
        let targets = reference.target.files().iter().map(other).collect::<Option<Vec<_>>>()?;
        (!targets.is_empty()).then_some(Use { index, reference, targets })
    };
    repository.code(path).sites().filter_map(all).collect()
}

sdk::rule!(check);
