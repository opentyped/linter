//! `slim`: most functions of a package are slim: short, and deciding little. The few that are not stand out, and are
//! read with care; where most are not, the package is hard to read.
//!
//! ```kdl
//! slim lines=12 decisions=3 most=80
//! ```
//!
//! A function is slim when it has at most `lines` lines and `decisions` decisions: its branches, matches, loops and
//! returns. A package where fewer than `most` in a hundred of its functions are slim is told of, with the heaviest.
//! Tests are not counted.

use std::collections::BTreeMap;

use sdk::{
    Config, Declaration, File, Filter, Finding, Id, Kind, Path, Piece, Place, Project, Selection,
    Shape, Verdict,
};

/// How many of the heaviest are named.
const NAMED: usize = 5;

/// One function, and how heavy it is.
struct Weight {
    name: String,
    at: String,
    lines: u32,
    decisions: usize,
}

fn check(config: &Config, place: &Place, project: &Project) -> Verdict {
    let (lines, decisions, most): (u32, usize, usize) =
        (config.prop("lines")?, config.prop("decisions")?, config.prop("most")?);
    let path: Option<String> = config.prop("path")?;
    let Selection { paths, findings: mut found } = Filter::from(path).select(&place.code);
    let files = paths.iter().map(|path| project.file(path));
    let mut packages: BTreeMap<String, Vec<Weight>> = BTreeMap::new();
    for file in files {
        let Some(package) = file.package() else { continue };
        packages.entry(package.manifest).or_default().extend(weights(project, file));
    }
    for (manifest, mut all) in packages {
        let slim = all.iter().filter(|it| it.lines <= lines && it.decisions <= decisions).count();
        if slim * 100 >= most * all.len() {
            continue;
        }
        all.sort_by_key(|it| std::cmp::Reverse((it.decisions, it.lines)));
        let heaviest = all.iter().take(NAMED).map(|it| {
            format!("`{}` at {}: {} lines, {} decisions", it.name, it.at, it.lines, it.decisions)
        });
        // The counts are in the hint: what was accepted stays known while they change.
        let message = format!("fewer than {most} in a hundred of its functions are slim");
        let hint = format!(
            "{slim} of {} are; ask each thing what it knows, in a function of its own: {}",
            all.len(),
            heaviest.collect::<Vec<_>>().join("; ")
        );
        found.push(Finding::at(&Path::from(manifest), None, message).hint(hint));
    }
    Ok(found)
}

/// The functions of `file` that are not tests, each with how heavy it is.
fn weights(project: &Project, file: File) -> Vec<Weight> {
    let pieces = file.pieces();
    let functions = project.code(file.path).declarations().into_iter();
    let functions = functions
        .filter(|it| matches!(it.symbol.kind, Kind::Function | Kind::Method) && it.span.lines > 0);
    functions.map(|function| weight(&function, &pieces, file.path)).collect()
}

/// How heavy `function` is, of the `pieces` of its file at `path`.
fn weight(function: &Declaration, pieces: &[Piece], path: &Path) -> Weight {
    let decides = |piece: &&Piece| {
        Id::from(piece.node) == function.id
            && matches!(piece.shape, Shape::Branch | Shape::Match | Shape::Loop | Shape::Return)
    };
    Weight {
        name: function.symbol.name.clone(),
        at: format!("{path}:{}", function.span.first),
        lines: function.span.lines,
        decisions: pieces.iter().filter(decides).count(),
    }
}

sdk::rule!(check);
