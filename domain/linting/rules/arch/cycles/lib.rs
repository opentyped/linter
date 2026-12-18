//! `cycles`: no circle of things that use each other.
//!
//! ```kdl
//! cycles "files"
//! layer "packages" "packages/*" { cycles "instances" }
//! ```
//!
//! Something re-exported is used where it is declared, not where it is passed on. Where a
//! language has all files of a directory be one module, as Go, that is what is in a circle.

use std::collections::{BTreeMap, BTreeSet};

use pathfinding::prelude::{bfs_loop, strongly_connected_components};
use sdk::{
    Finding, Path, Place, Programs, Reference, Repository, Setting, Verdict, reference::Target,
};

type Uses = BTreeMap<String, BTreeSet<String>>;

fn check(setting: &Setting, place: &Place, repository: &Repository, _: &Programs) -> Verdict {
    let instances = match setting.argument()?.as_str() {
        "files" => false,
        "instances" if (place.layer.depth() == 0) => {
            return Err("only a layer has instances".into());
        }
        "instances" => true,
        _ => return Err("`cycles` is of \"files\" or of \"instances\"".into()),
    };
    let depth = place.layer.depth();
    let name = |path: &Path| {
        let file = repository.file(path);
        let instance = depth.checked_sub(1).and_then(|at| file.instances.get(at));
        let instance = instance.filter(|_| instances).map(|instance| instance.path.to_string());
        instance.unwrap_or_else(|| file.unit())
    };
    let mut uses = Uses::new();
    for path in &place.sources {
        let from = name(path);
        let to = repository
            .code(path)
            .references()
            .into_iter()
            .filter_map(|named| declares(repository, named));
        let to = to.map(|to| name(&to)).filter(|to| *to != from);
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
    Ok(circles(&uses).into_iter().map(tell).collect())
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
