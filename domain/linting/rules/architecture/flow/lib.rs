//! `flow`: prevent general layers from depending on more specialized layers.
//!
//! ```kdl
//! flow
//! layer "packages" "packages/*" { describe std "generic" }
//! layer "apps" "apps/*" { describe entrypoint "what people run" }
//! ```
//!
//! Each layer needs a level. Set it with `describe` or inherit it from the parent layer. A layer
//! may depend on its own level and any earlier level in this list.
//!
//! - `std` is reusable in any project.
//! - `external` is reusable in projects in the same field.
//! - `domain` contains logic specific to this project.
//! - `entrypoint` assembles and starts the application.
//!
//! The `uses` rule can restrict dependencies further. To fix a violation, move shared code to a
//! more general layer or pass the dependency in.

use std::collections::BTreeSet;

use sdk::{Context, Finding, FindingGroups, Verdict};

fn check(ctx: &Context) -> Verdict {
    let Context { area, repository, .. } = ctx;
    let (mut found, mut silent) = (Vec::new(), BTreeSet::new());
    for path in &area.files {
        let instances = repository.file(path).instances;
        let Some(own) = instances.innermost().and_then(|instance| instance.level) else {
            silent.extend(instances.first().map(|instance| instance.layer.clone()));
            continue;
        };
        let mut groups = FindingGroups::new(&mut found);
        for (index, reference) in repository.code(path).sites() {
            // Of all that it may be, the most general.
            let all = reference.target.files().iter().map(|to| repository.file(to).instances);
            let all = all.map(|there| Some((there.innermost()?.level?, there)));
            let Some(all) = all.collect::<Option<Vec<_>>>() else { continue };
            let least = all.into_iter().min_by_key(|(level, _)| *level);
            let Some((level, there)) = least else { continue };
            let there = there.layer();
            if level <= own {
                continue;
            }
            groups.record(there.clone(), index, || {
                let name = reference.name.text();
                let message = format!("is {own}, and uses `{name}` of `{there}`, which is {level}");
                let hint = format!("move what both need to where {own} may use it, or pass it in");
                Finding::at(path, reference.line, message).hint(hint)
            });
        }
    }
    let levels = "`describe std \"…\"`, or external, domain or entrypoint";
    found.extend(silent.iter().map(|layer| {
        let message = format!("`{layer}` does not say how general it is");
        Finding::of_spec(message).hint(levels)
    }));
    Ok(found)
}

sdk::rule!(check);
