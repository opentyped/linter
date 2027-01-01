//! `inherit`: require packages to inherit shared dependencies and flag unused workspace entries.
//!
//! ```kdl
//! inherit
//! ```
//!
//! When a registry dependency is available through Cargo’s `[workspace.dependencies]` or a pnpm
//! catalog, reference that entry instead of repeating the version. Remove entries no checked
//! package inherits. Peer dependencies may specify their own ranges. Maven dependency management is
//! exempt.

use std::collections::{BTreeMap, BTreeSet};

use sdk::{Context, Dependency, Finding, Offer, Verdict};

fn check(ctx: &Context) -> Verdict {
    let Context { area, repository, .. } = ctx;
    let (mut found, mut offered) = (Vec::new(), BTreeMap::new());
    let mut taken = BTreeSet::new();
    for path in &area.files {
        let manifest = repository.manifest(path);
        let offers = manifest.offers();
        if offers.is_empty() {
            continue;
        }
        for dependency in manifest.dependencies() {
            let Some(offer) = matching_offer(&offers, &dependency) else { continue };
            let root = &offer.workspace;
            if dependency.inherited.is_some() {
                taken.insert((root.clone(), offer.name.clone()));
                continue;
            }
            let message =
                format!("says for itself what `{}` is, which {root} has", dependency.name);
            found.push(Finding::at(path, dependency.line, message).hint("inherit it from there"));
        }
        offered.extend(offers.into_iter().map(|it| ((it.workspace, it.name), it.dependency)));
    }
    let idle = offered.into_iter().filter(|(offer, _)| !taken.contains(offer));
    found.extend(idle.map(|((root, _), dependency)| {
        let message = format!("has `{}`, which no package takes", dependency.name);
        Finding::at(&root, dependency.line, message).hint("remove it")
    }));
    Ok(found)
}

/// An inherited key can differ from the package name. Never substitute a different offer for it.
fn matching_offer<'a>(offers: &'a [Offer], dependency: &Dependency) -> Option<&'a Offer> {
    if let Some(key) = &dependency.inherited {
        return offers.iter().find(|offer| &offer.name == key);
    }
    if !dependency.is_published() {
        return None;
    }
    offers.iter().find(|offer| offer.dependency.name == dependency.name)
}

sdk::rule!(check);
