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

use sdk::{
    Context, Dependency, Finding, Offer, Verdict,
    dependency::{Purpose, Source},
};

fn check(ctx: &Context) -> Verdict {
    let Context { area, repository, .. } = ctx;
    let (mut found, mut offered) = (Vec::new(), BTreeMap::new());
    let mut taken = BTreeSet::new();
    for path in &area.files {
        let manifest = repository.manifest(path);
        let offers = manifest.offers();
        let needed = if offers.is_empty() { Vec::new() } else { manifest.dependencies() };
        for (one, offer) in needed.iter().filter_map(|one| Some((one, has(&offers, one)?))) {
            let root = &offer.workspace;
            if one.inherited.is_some() {
                taken.insert((root.clone(), offer.name.clone()));
                continue;
            }
            let message = format!("says for itself what `{}` is, which {root} has", one.name);
            found.push(Finding::at(path, one.line, message).hint("inherit it from there"));
        }
        offered.extend(offers.into_iter().map(|it| ((it.workspace, it.name), it.dependency)));
    }
    let idle = offered.into_iter().filter(|(offer, _)| !taken.contains(offer));
    found.extend(idle.map(|((root, _), what)| {
        let message = format!("has `{}`, which no package takes", what.name);
        Finding::at(&root, what.line, message).hint("remove it")
    }));
    Ok(found)
}

/// The one of `offers` that `one` is, or could be.
fn has<'a>(offers: &'a [Offer], one: &Dependency) -> Option<&'a Offer> {
    offers.iter().find(|offer| match &one.inherited {
        Some(name) => offer.name == *name,
        // What will do for who takes it is a range of its own.
        None if one.purpose == Purpose::Peer => false,
        None => offer.dependency.name == one.name && one.source == Source::Registry,
    })
}

sdk::rule!(check);
