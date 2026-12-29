//! Dependency direction at layer boundaries, with file evidence for a selected path.
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet},
    fmt::Write as _,
    path::Path,
};

use anyhow::Result;
use arch::{Arch, Linter, levels};
use graph::{Reference, Ties};
use host::{Report, Repository};
use spec::{
    Spec,
    layer::{Chain, Instance, Places},
};

const RULES: &[&str] = &["uses", "flow", "cycles"];

pub(crate) fn render(arch: &Arch, path: Option<&str>) -> Result<String> {
    let scope = path.map(|p| arch.root.existing(p)).transpose()?.unwrap_or_default();
    let (repository, mut report) = Linter::locked(arch)?.inspect(RULES)?;
    let places = repository.places();
    let edges = Edges::collect(&repository, &places, &scope);
    edges.filter(&scope, &mut report);
    let mut text = String::new();
    findings(&report, &mut text)?;
    levels(&repository, &places, &scope, &mut text)?;
    edges.show(&mut text)?;
    edges.policy(&repository.spec, &scope, &mut text)?;
    Ok(text)
}

#[derive(Default)]
struct Edges {
    layers: BTreeMap<(Chain, Chain), Counts>,
    files: BTreeMap<(String, String), Counts>,
    selected: BTreeSet<Chain>,
    incoming: BTreeSet<(String, u32)>,
}

#[derive(Default)]
struct Counts {
    declarations: usize,
    files: usize,
    line: u32,
}

impl Counts {
    fn add(&mut self, reference: &Reference) {
        let line = u32::from(reference.line);
        if self.line == 0 || self.line > line {
            self.line = line;
        }
        if reference.target.declaration().is_some() {
            self.declarations += 1;
        } else {
            self.files += 1;
        }
    }
}

impl Edges {
    fn collect(repo: &Repository, places: &Places, scope: &str) -> Self {
        let graph = &repo.graph;
        let mut edges = Self::default();
        for file in &graph.files {
            if within(&file.path, scope) {
                edges.include(places, &file.path);
            }
        }
        for (source, target, reference) in Ties::references(graph) {
            let from = &graph.files[source.index()].path;
            let to = &graph.files[target.index()].path;
            if !within(from, scope) && !within(to, scope) {
                continue;
            }
            if !scope.is_empty() {
                edges.detail(places, from, to, reference);
            }
            if let Some(pair) = boundary(places, from, to) {
                edges.layers.entry(pair).or_default().add(reference);
            }
        }
        edges
    }

    fn include(&mut self, places: &Places, path: &str) {
        self.selected.extend(places.get(path).unwrap_or_default().iter().map(Instance::chain));
    }

    fn detail(&mut self, places: &Places, from: &str, to: &str, reference: &Reference) {
        self.include(places, from);
        self.include(places, to);
        self.incoming.insert((from.to_owned(), reference.line.into()));
        self.files.entry((from.to_owned(), to.to_owned())).or_default().add(reference);
    }

    fn filter(&self, scope: &str, report: &mut Report) {
        if scope.is_empty() {
            return;
        }
        for group in [&mut report.findings, &mut report.excepted] {
            group.retain(|f| {
                f.path == Spec::FILE
                    || within(&f.path, scope)
                    || within(scope, &f.path)
                    || self.incoming.contains(&(f.path.clone(), f.line.map_or(0, u32::from)))
            });
        }
    }

    fn policy(&self, spec: &Spec, scope: &str, text: &mut String) -> Result<()> {
        writeln!(
            text,
            "\nDeclared order (earlier siblings first) | uses targets are relative to the parent"
        )?;
        let active = RULES
            .iter()
            .filter(|name| spec.checks().iter().any(|c| c.rule().as_str() == **name))
            .copied()
            .collect::<Vec<_>>();
        writeln!(
            text,
            "Configured checks: {}",
            if active.is_empty() { "none".to_owned() } else { active.join(", ") }
        )?;
        for (chain, layer) in spec.layers().all() {
            if !scope.is_empty() && !self.selected.contains(&chain) {
                continue;
            }
            write!(text, "{} {chain}", layer.line())?;
            let checks =
                spec.checks().iter().filter(|c| c.chain() == &chain && c.rule().as_str() == "uses");
            let mut declared = false;
            for check in checks {
                declared = true;
                write!(text, " | {} {}", check.line(), check.text())?;
            }
            writeln!(text, "{}", if declared { "" } else { " | no local uses check" })?;
        }
        Ok(())
    }

    fn show(&self, text: &mut String) -> Result<()> {
        writeln!(
            text,
            "\nObserved caller -> dependency (non-test references: declaration / file only)\nSame-layer arrows cross separate instances."
        )?;
        for ((from, to), count) in &self.layers {
            writeln!(text, "{from} -> {to}  {}/{}", count.declarations, count.files)?;
        }
        if self.layers.is_empty() {
            writeln!(text, "No resolved layer crossings.")?;
        }
        for ((from, to), count) in self.files.iter().take(60) {
            writeln!(
                text,
                "{from}:{} -> {to}  {}/{}",
                count.line, count.declarations, count.files
            )?;
        }
        if self.files.len() > 60 {
            writeln!(text, "Showing 60 of {} file pairs. Narrow path for more.", self.files.len())?;
        }
        Ok(())
    }
}

// Use the full graph even for a single file so ranks agree with the map.
fn levels(repo: &Repository, places: &Places, scope: &str, text: &mut String) -> Result<()> {
    let units = levels::units(repo, places, &Ties::of(&repo.graph))?;
    let mut selected: Vec<_> = units
        .iter()
        .filter(|unit| {
            unit.files.iter().any(|id| within(&repo.graph.files[id.index()].path, scope))
        })
        .collect();
    if selected.is_empty() {
        writeln!(
            text,
            "No non-test source was parsed here. Check language coverage with `stopslop gaps` before judging dependencies."
        )?;
        return Ok(());
    }
    writeln!(text, "\nDependency rows (caller -> direct dependencies, row 0 at the bottom)")?;
    selected.sort_by_key(|unit| Reverse(unit.rank));
    for unit in selected.iter().take(60) {
        row(text, unit, &units)?;
    }
    if selected.len() > 60 {
        writeln!(text, "Showing 60 of {} units. Narrow the path for more.", selected.len())?;
    }
    Ok(())
}

fn row(text: &mut String, unit: &levels::Unit, units: &[levels::Unit]) -> Result<()> {
    let level = unit.level.map_or_else(|| "unclassified".to_owned(), |l| l.to_string());
    let layer = unit.chain.to_string();
    let name = match unit.chain.names().last() {
        Some(last) if last.as_str() == unit.name => layer,
        Some(_) => format!("{layer} ({})", unit.name),
        None => unit.name.clone(),
    };
    write!(text, "{} {level} {name}", unit.rank)?;
    for (i, &id) in unit.uses.iter().enumerate() {
        let target = &units[id];
        let warning = match (unit.level, target.level) {
            _ if target.rank == unit.rank => " (cycle)",
            (Some(from), Some(to)) if to > from => " (upward)",
            _ => "",
        };
        let separator = if i == 0 { " -> " } else { ", " };
        write!(text, "{separator}{}{warning}", target.name)?;
    }
    writeln!(text)?;
    Ok(())
}

fn within(path: &str, scope: &str) -> bool {
    Path::new(path).starts_with(scope)
}

fn boundary(places: &Places, from: &str, to: &str) -> Option<(Chain, Chain)> {
    let mut pair = places.get(from)?.iter().zip(places.get(to)?);
    let (left, right) = pair.find(|(a, b)| a.path != b.path)?;
    Some((left.chain(), right.chain()))
}

fn findings(report: &Report, text: &mut String) -> Result<()> {
    writeln!(
        text,
        "Dependency findings: {} open, {} excepted",
        report.findings.len(),
        report.excepted.len()
    )?;
    for found in &report.findings {
        let line = found.line.map(|v| format!(":{v}")).unwrap_or_default();
        writeln!(
            text,
            "{}{line} [{} stopslop.spec:{}] {}",
            found.path,
            found.rule,
            found.spec.map_or(0, u32::from),
            found.message
        )?;
        if let Some(hint) = &found.hint {
            writeln!(text, "  {hint}")?;
        }
    }
    for skipped in &report.unasked {
        writeln!(text, "Skipped {skipped}: requires program access")?;
    }
    Ok(())
}
