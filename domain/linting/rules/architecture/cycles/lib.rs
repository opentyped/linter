//! `cycles`: no circle of things that use each other: files, the instances of a layer, or the
//! modules paths name.
//!
//! ```kdl
//! cycles "files"
//! layer "packages" "packages/*" { cycles "instances" }
//! cycles "modules" "crates/*/src/*"
//! ```
//!
//! A module is each directory or file a path matches, with all that is in it, as a layer's
//! instances are: `src/a.rs`, which its language has be one with `src/a/`, is one module with
//! it, `src/a`. A file in no module named is not counted. Something re-exported is used where
//! it is declared, not where it is passed on. Where a language has all files of a directory be
//! one module, as Go, that is what is in a circle, and no path cuts it.

mod grain;

use std::collections::{BTreeMap, BTreeSet};

use grain::Grain;
use pathfinding::prelude::{bfs_loop, strongly_connected_components};
use sdk::{
    File, Finding, Path, Place, Programs, Reference, Repository, Setting, Verdict,
    reference::Target,
};

type Uses = BTreeMap<String, BTreeSet<String>>;

fn check(setting: &Setting, place: &Place, repository: &Repository, _: &Programs) -> Verdict {
    let grain = Grain::read(setting, place)?;
    let files: Vec<File> = place.sources.iter().map(|path| repository.file(path)).collect();
    let mut uses = Uses::new();
    for file in &files {
        let Some(from) = grain.of(file) else { continue };
        let to = repository
            .code(&file.path)
            .references()
            .into_iter()
            .filter_map(|named| declares(repository, named));
        let to = to.filter_map(|to| grain.of(&repository.file(&to))).filter(|to| *to != from);
        uses.entry(from.clone()).or_default().extend(to);
    }
    // Only what is checked here: the rest is another check's.
    let here: BTreeSet<String> = uses.keys().cloned().collect();
    for to in uses.values_mut() {
        to.retain(|to| here.contains(to));
    }
    let tell = |circle: Vec<String>| {
        let message = format!("is in a circle: {} → {}", circle.join(" → "), circle[0]);
        Finding::at(&Path::from(circle[0].as_str()), None, message)
            .hint("move what both need to a place below them")
    };
    let mut found = grain.faults(&files);
    found.extend(circles(&uses).into_iter().map(tell));
    Ok(found)
}

/// The file that declares what is named. Of one that declares nothing, and so only passes on
/// what others do, it is not known which.
fn declares(repository: &Repository, reference: Reference) -> Option<Path> {
    let Target::File(target) = reference.target else { return None };
    let says = |path: &Path| repository.code(path).declarations().len() > 1;
    reference.declared.or_else(|| Some(target).filter(says))
}

/// A shortest circle through each name that is in one. Letting one of them off says nothing of
/// the others, so each is told.
fn circles(uses: &Uses) -> Vec<Vec<String>> {
    let names: Vec<&String> = uses.keys().collect();
    let next = |name: &&String| uses[*name].iter().collect::<Vec<_>>();
    // What is in no circle is alone in its part: only where several are, a way back is looked for.
    let parts = strongly_connected_components(&names, next);
    let mut within: Vec<&String> =
        parts.into_iter().filter(|part| part.len() > 1).flatten().collect();
    within.sort_unstable();
    let ways = within.into_iter().filter_map(|name| bfs_loop(&name, next));
    // Each ends where it starts.
    ways.map(|way| way[..way.len() - 1].iter().map(|name| (*name).clone()).collect()).collect()
}

sdk::rule!(check);
