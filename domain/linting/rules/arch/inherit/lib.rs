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
    Config, Dependency, Finding, Line, Offer, Path, Place, Project, Purpose, Source, Verdict,
};

fn check(_: &Config, place: &Place, project: &Project) -> Verdict {
    let (mut found, mut offered) = (Vec::new(), BTreeMap::new());
    let mut taken = BTreeSet::new();
    for path in &place.files {
        let file = project.file(path);
        let offers = file.manifest().offers();
        let needed = if offers.is_empty() { Vec::new() } else { file.manifest().dependencies() };
        for (one, (root, offer)) in needed.iter().filter_map(|one| Some((one, has(&offers, one)?)))
        {
            if one.inherited.is_some() {
                taken.insert((root.clone(), offer.name.clone()));
                continue;
            }
            let message = format!("says for itself what `{}` is, which {root} has", one.package);
            found.push(
                Finding::at(file.path, Line::from(one.line), message).hint("inherit it from there"),
            );
        }
        offered.extend(offers.into_iter().map(|(root, it)| ((root, it.name), it.what)));
    }
    let idle = offered.into_iter().filter(|(offer, _)| !taken.contains(offer));
    found.extend(idle.map(|((root, _), what)| {
        let message = format!("has `{}`, which no package takes", what.package);
        Finding::at(&Path::from(root), Line::from(what.line), message).hint("remove it")
    }));
    Ok(found)
}

/// The one of `offers` that `one` is, or could be.
fn has<'a>(offers: &'a [(String, Offer)], one: &Dependency) -> Option<&'a (String, Offer)> {
    offers.iter().find(|(_, offer)| match &one.inherited {
        Some(name) => offer.name == *name,
        // What will do for who takes it is a range of its own.
        None if one.purpose == Some(Purpose::Peer) => false,
        None => offer.what.package == one.package && matches!(one.source, Source::Registry),
    })
}

sdk::rule!(check);
