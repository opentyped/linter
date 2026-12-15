//! `cycles`: no circle of things that use each other.
//!
//! ```kdl
//! cycles "files"
//! layer "packages" "packages/*" { cycles "instances" }
//! ```
//!
//! Something re-exported is used where it is declared, not where it is passed on.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use kit::{Config, Project, Reference, Result, Target};

type Uses = BTreeMap<String, BTreeSet<String>>;

fn check(config: &Config, project: &Project) -> Result {
    let instances = match config.word()?.as_str() {
        "files" => false,
        "instances" if project.layers.is_empty() => {
            return Err("only a layer has instances".to_owned());
        }
        "instances" => true,
        _ => return Err("`cycles` is of \"files\" or of \"instances\"".to_owned()),
    };
    let depth = project.layers.len();
    let name = |path: &str| {
        let place = project.places(path).into_iter().nth(depth.checked_sub(1)?);
        place.filter(|_| instances).map(|place| place.instance)
    };
    let mut uses = Uses::new();
    for path in &project.sources {
        let from = name(path).unwrap_or_else(|| path.clone());
        let to = project.references(path).into_iter().filter_map(|one| declares(project, one));
        let to = to.map(|to| name(&to).unwrap_or(to)).filter(|to| *to != from);
        uses.entry(from.clone()).or_default().extend(to);
    }
    // Only what is checked here: the rest is another check's.
    let here: BTreeSet<String> = uses.keys().cloned().collect();
    for to in uses.values_mut() {
        to.retain(|to| here.contains(to));
    }
    let tell = |circle: Vec<String>| {
        let message = format!("is in a circle: {} → {}", circle.join(" → "), circle[0]);
        kit::finding(&circle[0], None, message).hint("move what both need to a place below them")
    };
    Ok(circles(uses).into_iter().map(tell).collect())
}

/// The file that declares what is named. Of one that declares nothing, and so only passes on
/// what others do, it is not known which.
fn declares(project: &Project, reference: Reference) -> Option<String> {
    let Target::File(target) = reference.target else { return None };
    reference.declared.or_else(|| Some(target).filter(|it| project.nodes(it).len() > 1))
}

/// A shortest circle through each name that is in one. Letting one of them off says nothing of
/// the others, so each is told.
fn circles(mut uses: Uses) -> Vec<Vec<String>> {
    // What uses nothing, or is used by nothing, is in no circle; nor is what is left so.
    loop {
        let targets: BTreeSet<String> = uses.values().flatten().cloned().collect();
        let before = uses.len();
        uses.retain(|name, to| targets.contains(name) && !to.is_empty());
        let left: BTreeSet<String> = uses.keys().cloned().collect();
        for to in uses.values_mut() {
            to.retain(|to| left.contains(to));
        }
        if uses.len() == before {
            break;
        }
    }
    uses.keys().filter_map(|name| circle(&uses, name)).collect()
}

/// The shortest way from `start` back to it.
fn circle(uses: &Uses, start: &str) -> Option<Vec<String>> {
    let mut from: BTreeMap<&str, &str> = BTreeMap::new();
    let mut next = VecDeque::from([start]);
    while let Some(name) = next.pop_front() {
        for to in uses.get(name)? {
            let known = from.contains_key(to.as_str());
            from.entry(to).or_insert(name);
            next.extend(Some(to.as_str()).filter(|_| !known));
        }
        let Some(last) = from.get(start) else { continue };
        let back = |name: &&str| from.get(name).copied().filter(|_| *name != start);
        let mut way: Vec<String> =
            std::iter::successors(Some(*last), back).map(str::to_owned).collect();
        way.reverse();
        return Some(way);
    }
    None
}

kit::rule!(check);
