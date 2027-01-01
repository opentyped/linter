//! `cycles`: find circular dependencies between files, layer instances or modules.
//!
//! ```kdl
//! cycles "files"
//! layer "packages" "packages/*" { cycles "instances" }
//! cycles "modules" "crates/*/src/*"
//! ```
//!
//! - `files` checks individual source files. Go files in one directory always stay together.
//! - `instances` checks dependencies between the files or directories matched by a layer. Use it
//!   inside that layer.
//! - `modules` groups each matching file or directory with its contents. For example, `src/*`
//!   groups `src/a.rs` with `src/a/` in Rust. Each glob must match. Files outside these groups are
//!   skipped.
//!
//! The check ignores tests and follows re-exports to the original declaration when known. It
//! reports a shortest cycle for each participant. Break the cycle by moving shared code into a
//! module both sides can use.

mod grain;

use std::collections::{BTreeMap, BTreeSet};

use grain::Grain;
use pathfinding::prelude::{bfs_loop, strongly_connected_components};
use sdk::{Context, File, Finding, Path, Reference, Repository, Verdict, reference::Target};

type Uses = BTreeMap<String, BTreeSet<String>>;

fn check(ctx: &Context) -> Verdict {
    let Context { setting, area, repository, .. } = ctx;
    let grain = Grain::read(setting, area)?;
    let files: Vec<File> = area.sources.iter().map(|path| repository.file(path)).collect();
    let mut uses = Uses::new();
    let mut has_declarations = BTreeMap::new();
    for file in &files {
        let Some(from) = grain.of(file) else { continue };
        let to = repository
            .code(&file.path)
            .references()
            .into_iter()
            .filter_map(|named| declares(repository, named, &mut has_declarations));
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
            .local()
            .hint("move what both need to a place below them")
    };
    let mut found = grain.faults(&files);
    found.extend(circles(&uses).into_iter().map(tell));
    Ok(found)
}

/// Prefer the original declaration through re-exports. When that is unknown,
/// check once per target whether it declares anything beyond the file itself.
fn declares(
    repository: &Repository,
    reference: Reference,
    known: &mut BTreeMap<Path, bool>,
) -> Option<Path> {
    let Target::File(target) = reference.target else { return None };
    reference.declared.or_else(|| {
        let says = known
            .entry(target.clone())
            .or_insert_with(|| repository.code(&target).declarations().len() > 1);
        says.then_some(target)
    })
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
