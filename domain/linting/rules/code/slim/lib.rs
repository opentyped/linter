//! `slim`: require a minimum share of each package’s functions to meet line and decision limits.
//!
//! ```kdl
//! slim lines=12 decisions=3 most=80
//! ```
//!
//! `most` is the minimum percentage (0–100), rounded up to a whole function. Both limits
//! apply. `lines` counts the full declaration. `decisions` counts branches, matches, loops
//! and explicit returns. `path` limits the files counted. Tests and files without a package
//! are skipped.
//!
//! A failing package lists up to five functions over a limit, starting with the most decisions.
//! Simplify their control flow or extract smaller functions.

use std::collections::BTreeMap;

use sdk::{
    Context, Filter, Finding, Line, Path, Repository, Verdict, code::Shape, declaration::Kind,
};

/// How many of the heaviest are named.
const NAMED: usize = 5;

/// One function, and how heavy it is.
struct Weight {
    name: String,
    path: Path,
    line: Line,
    lines: u32,
    decisions: usize,
}

fn check(ctx: &Context) -> Verdict {
    let Context { setting, area, repository, .. } = ctx;
    let (lines, decisions, most): (u32, usize, usize) =
        (setting.property("lines")?, setting.property("decisions")?, setting.property("most")?);
    let path: Option<String> = setting.property("path")?;
    if most > 100 {
        return Err("`most` must be a percentage from 0 to 100".into());
    }
    let filter = Filter::from(path);
    let mut found = filter.faults(&area.sources);
    let mut packages: BTreeMap<Path, Vec<Weight>> = BTreeMap::new();
    for path in filter.select(&area.sources) {
        let Some(package) = repository.file(path).package else { continue };
        packages.entry(package.manifest).or_default().extend(weights(repository, path));
    }
    for (manifest, mut all) in packages {
        let total = all.len();
        all.retain(|it| it.lines > lines || it.decisions > decisions);
        let slim = total - all.len();
        let required = (most * total).div_ceil(100);
        if slim >= required {
            continue;
        }
        all.sort_by_key(|it| std::cmp::Reverse((it.decisions, it.lines)));
        let heaviest = all.iter().take(NAMED).map(|it| {
            let Weight { name, path, line, lines, decisions } = it;
            format!("`{name}` at {path}:{line}: lines={lines}, decisions={decisions}")
        });
        let message = format!("fewer than {most} in a hundred of its functions are slim");
        let hint = format!(
            "{slim}/{total} pass, {required} required. Limits per function: {lines} lines and {decisions} decisions. Over limit: {}",
            heaviest.collect::<Vec<_>>().join("; ")
        );
        found.push(Finding::at(&manifest, None, message).hint(hint));
    }
    Ok(found)
}

/// Count decisions once per file, then visit routines in declaration order.
fn weights(repository: &Repository, path: &Path) -> Vec<Weight> {
    let mut decisions = BTreeMap::new();
    for piece in repository.code(path).pieces() {
        if matches!(piece.shape, Shape::Branch | Shape::Match | Shape::Loop | Shape::Return) {
            *decisions.entry(piece.declaration).or_default() += 1;
        }
    }
    let functions = repository.code(path).declarations().into_iter();
    functions
        .filter(|it| matches!(it.symbol.kind, Kind::Function | Kind::Method) && it.span.lines > 0)
        .map(|function| Weight {
            name: function.symbol.name,
            path: path.clone(),
            line: function.span.first,
            lines: function.span.lines,
            decisions: decisions.get(&function.id).copied().unwrap_or_default(),
        })
        .collect()
}

sdk::rule!(check);
