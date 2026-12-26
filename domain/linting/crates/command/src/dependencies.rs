//! Dependency direction at layer boundaries, with file evidence for a selected path.
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write as _,
    path::Path,
};

use anyhow::Result;
use arch::{Arch, Linter};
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
    let edges = Edges::collect(&repository, &scope);
    edges.filter(&scope, &mut report);
    let mut text = String::new();
    findings(&report, &mut text)?;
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
    fn collect(repo: &Repository, scope: &str) -> Self {
        let graph = &repo.graph;
        let places = repo.places();
        let mut edges = Self::default();
        for file in &graph.files {
            if within(&file.path, scope) {
                edges.include(&places, &file.path);
            }
        }
        for (source, target, reference) in Ties::references(graph) {
            let from = &graph.files[source.index()].path;
            let to = &graph.files[target.index()].path;
            if !within(from, scope) && !within(to, scope) {
                continue;
            }
            if !scope.is_empty() {
                edges.detail(&places, from, to, reference);
            }
            if let Some(pair) = boundary(&places, from, to) {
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
        for group in [&mut report.findings, &mut report.accepted, &mut report.excepted] {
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
        "Dependency findings: {} open, {} accepted, {} excepted",
        report.findings.len(),
        report.accepted.len(),
        report.excepted.len()
    )?;
    for found in &report.findings {
        let line = found.line.map(|v| format!(":{v}")).unwrap_or_default();
        writeln!(
            text,
            "{}{line} [{} arch.spec:{}] {}",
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
