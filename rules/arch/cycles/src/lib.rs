//! `cycles`: no circle of things that use each other.
//!
//! ```kdl
//! cycles "files"
//! layer "packages" "packages/*" { cycles "instances" }
//! ```
//!
//! Something re-exported is used where it is declared, not where it is passed on.

use std::collections::{BTreeMap, BTreeSet};

use kit::{Config, Finding, Project, Reference, Result, Rule, Target};

struct Cycles;

type Uses = BTreeMap<String, BTreeSet<String>>;

impl Rule for Cycles {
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
            let hint = Some("move what both need to a place below them".to_owned());
            Finding { hint, ..kit::finding(&circle[0], None, message) }
        };
        Ok(circles(uses).into_iter().map(tell).collect())
    }
}

/// The file that declares what is named. Of one that declares nothing, and so only passes on
/// what others do, it is not known which.
fn declares(project: &Project, reference: Reference) -> Option<String> {
    let Target::File(target) = reference.target else { return None };
    reference.declared.or_else(|| Some(target).filter(|it| project.nodes(it).len() > 1))
}

/// A shortest circle through the first of each set of names that all reach each other.
fn circles(mut uses: Uses) -> Vec<Vec<String>> {
    let mut circles = Vec::new();
    while let Some(first) = uses.keys().next().cloned() {
        if let Some(circle) = circle(&uses, &first) {
            let back = |name: &String| path(&uses, name, &first).is_some();
            let all = uses.keys().filter(|name| path(&uses, &first, name).is_some() && back(name));
            let all: Vec<String> = all.cloned().collect();
            uses.retain(|name, _| !all.contains(name));
            circles.push(circle);
        }
        uses.remove(&first);
    }
    circles
}

/// The shortest way from `start` back to it.
fn circle(uses: &Uses, start: &str) -> Option<Vec<String>> {
    let next = uses.get(start)?.iter().filter_map(|next| path(uses, next, start));
    let mut shortest = next.min_by_key(Vec::len)?;
    shortest.pop();
    shortest.insert(0, start.to_owned());
    Some(shortest)
}

/// The shortest way from `start` to `end`, both in it.
fn path(uses: &Uses, start: &str, end: &str) -> Option<Vec<String>> {
    let mut ways = std::collections::VecDeque::from([vec![start.to_owned()]]);
    let mut seen = BTreeSet::from([start.to_owned()]);
    while let Some(way) = ways.pop_front() {
        let last = way.last()?;
        if last == end {
            return Some(way);
        }
        let next = uses.get(last).into_iter().flatten();
        for next in next.filter(|next| seen.insert((*next).clone())) {
            ways.push_back([way.as_slice(), std::slice::from_ref(next)].concat());
        }
    }
    None
}

kit::rule!(Cycles);
