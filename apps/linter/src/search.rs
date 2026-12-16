//! Code about a question, and code that is like some: ranked, and with what is around it.

use std::collections::BTreeSet;

use anyhow::{Result, ensure};
use arch::{Arch, Project};
use graph::{Graph, Kind, Node, Outline, Reference, Search, Text, Uses, Words};
use model::Model;

use crate::{
    graph::{leads, one, place, seen},
    outline::{HIDDEN, Sees, may_see},
};

/// How many are answered when nobody says.
pub(crate) const MAX: usize = 8;

/// How many letters of code come with them: an agent is given no more at once.
const CODE: usize = 24_000;

/// How many of what uses something, or is used by it, are named.
const AROUND: usize = 8;

/// What is about `question`, the most first.
pub(crate) fn about(arch: &Arch, question: &str, max: usize, sees: Sees) -> Result<String> {
    let lock = arch.kept.locked()?;
    let project = arch.project(&lock)?;
    let texts = Search(&project.graph).texts(&project.root)?;
    let mut rankings = vec![Words::of(&texts).about(question)];
    if let Some(model) = arch.equipment(&lock)?.model()? {
        rankings.push(meant(&model, &texts, question));
    }
    let found = Search(&project.graph).fused(&rankings);
    let found = found.iter().map(|node| &project.graph.nodes[*node as usize]);
    // A file or an `impl` is shown by what is in it.
    let found = found.filter(|node| !matches!(node.kind, Kind::File | Kind::Impl));
    let found = found.filter(|node| sees(project.graph.path(node))).take(max);
    let found: Vec<(&Node, String)> = found.map(|node| (node, String::new())).collect();
    ensure!(!found.is_empty(), "no code here has a word of that: ask in other words");
    told(arch, &project, &found, sees)
}

/// The nodes of `texts` by how near `model` has them to `question`, the nearest first.
fn meant(model: &Model, texts: &[Text], question: &str) -> Vec<(u32, f64)> {
    let written: Vec<String> = texts.iter().map(|text| text.text.clone()).collect();
    let alike = model.alike(question, &written);
    let mut ranked: Vec<(u32, f64)> = texts.iter().map(|text| text.node).zip(alike).collect();
    ranked.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    ranked
}

/// What is like the one thing called `name`, and how much, the most first.
pub(crate) fn like(arch: &Arch, name: &str, max: usize, sees: Sees) -> Result<String> {
    let project = arch.project(&arch.kept.locked()?)?;
    let node = one(&project.graph, name)?;
    may_see(sees, project.graph.path(node), name)?;
    let same = |other: &Node| {
        other.kind == node.kind
            || [other, node].iter().all(|it| matches!(it.kind, Kind::Function | Kind::Method))
    };
    let found = Words::of(&Search(&project.graph).texts(&project.root)?).like(node.id);
    let found = found.iter().map(|(node, how)| (&project.graph.nodes[*node as usize], how));
    let found = found.filter(|(other, _)| same(other) && sees(project.graph.path(other)));
    let found = found.take(max);
    let found: Vec<(&Node, String)> =
        found.map(|(node, how)| (node, format!("{:.0}% ", how * 100.0))).collect();
    ensure!(!found.is_empty(), "nothing else here shares a word with `{name}`");
    told(arch, &project, &found, sees)
}

/// Each of `found` after what is said of it, with what is around it; and the code of the first,
/// as far as there is room.
fn told(arch: &Arch, project: &Project, found: &[(&Node, String)], sees: Sees) -> Result<String> {
    let graph = &project.graph;
    let (mut parts, mut room) = (Vec::new(), CODE);
    for (node, how) in found {
        let mut lines = vec![format!("{how}{} {}", place(graph, node), Outline(graph).says(node))];
        let from = |node: u32| sees(graph.path(&graph.nodes[node as usize]));
        let (by, hidden_by) = seen(Uses(graph).dependents(node), |it| from(it.from));
        let (maybe, hidden_maybe) =
            seen(Uses(graph).maybe(node), |(from, _)| sees(graph.path(from)));
        let (to, hidden_to) =
            seen(Uses(graph).dependencies(node), |it| leads(graph, it).is_none_or(sees));
        lines.extend(around("used by", &users(graph, &by)));
        lines.extend(around("may be used by", &unsure(graph, &maybe)));
        lines.extend(around("uses", &used(graph, &to)));
        let hidden = hidden_by + hidden_maybe + hidden_to;
        lines.extend((hidden > 0).then(|| format!("  {HIDDEN}: {hidden} more")));
        let code = arch.folder.code(graph.path(node), node.span)?;
        if code.len() <= room {
            room -= code.len();
            lines.push(code);
        } else {
            lines.push(format!("  {} lines, not shown: there is no room", node.span.lines()));
        }
        parts.push(lines.join("\n"));
    }
    Ok(parts.join("\n\n") + "\n")
}

fn around(what: &str, names: &[String]) -> Option<String> {
    let more = names.len().saturating_sub(AROUND);
    let more = if more > 0 { format!(" and {more} more") } else { String::new() };
    let names: Vec<&str> = names.iter().take(AROUND).map(String::as_str).collect();
    (!names.is_empty()).then(|| format!("  {what}: {}{more}", names.join(", ")))
}

fn users(graph: &Graph, by: &[&Reference]) -> Vec<String> {
    let from = by.iter().map(|it| &graph.nodes[it.from as usize]);
    once(from.map(|from| format!("{} {}", from.name, place(graph, from))))
}

/// By its name alone: what it is called on is of a type nobody says.
fn unsure(graph: &Graph, maybe: &[(&Node, u32)]) -> Vec<String> {
    let path = |from: &Node| graph.path(from).to_owned();
    maybe.iter().map(|(from, line)| format!("{} {}:{line}", from.name, path(from))).collect()
}

/// Each of `names` once, in order.
fn once(names: impl Iterator<Item = String>) -> Vec<String> {
    names.collect::<BTreeSet<_>>().into_iter().collect()
}

fn used(graph: &Graph, to: &[&Reference]) -> Vec<String> {
    let to = to.iter().filter_map(|it| it.to).map(|to| &graph.nodes[to as usize]);
    once(to.map(|to| format!("{} {}", to.name, place(graph, to))))
}
