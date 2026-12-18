//! `inherit`: what a workspace has for its packages, as `[workspace.dependencies]` and pnpm's
//! catalogs, one of them takes; and none says for itself what it could take from there.
//!
//! ```kdl
//! inherit
//! ```
//!
//! What Maven manages is for whatever others need too: nothing is said of it.

use std::collections::{BTreeMap, BTreeSet};

use sdk::{
    Config, Dependency, Finding, Place, Programs, Repository, Verdict, dependency, manifest,
};

fn check(_: &Config, place: &Place, repository: &Repository, _: &Programs) -> Verdict {
    let (mut found, mut offered) = (Vec::new(), BTreeMap::new());
    let mut taken = BTreeSet::new();
    for path in &place.files {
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
fn has<'a>(offers: &'a [manifest::Offer], one: &Dependency) -> Option<&'a manifest::Offer> {
    offers.iter().find(|offer| match &one.inherited {
        Some(name) => offer.name == *name,
        // What will do for who takes it is a range of its own.
        None if one.purpose == dependency::Purpose::Peer => false,
        None => offer.dependency.name == one.name && one.source == dependency::Source::Registry,
    })
}

sdk::rule!(check);
