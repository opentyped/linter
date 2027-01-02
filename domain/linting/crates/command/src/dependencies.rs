//! Dependency direction at layer boundaries, with file evidence for a selected path.
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet},
    fmt::{self, Display, Formatter, Write as _},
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

const RULES: &[&str] = &["uses", "flow", "cycles", "connect"];

pub(crate) fn render(arch: &Arch, path: Option<&str>) -> Result<String> {
    let scope = path.map(|p| arch.root.existing(p)).transpose()?.unwrap_or_default();
    let (repository, inspection) = Linter::locked(arch)?.inspect_in(RULES, &scope)?;
    let places = repository.places();
    let edges = Edges::collect(&repository, &places, &scope);
    let mut text = String::new();
    findings(&inspection.report, &mut text)?;
    for name in inspection.untraced {
        writeln!(text, "Incoming findings may be incomplete. Rule {name} did not report targets.")?;
    }
    levels(&repository, &places, &scope, &mut text)?;
    edges.show(&mut text)?;
    edges.policy(&repository.spec, &scope, &mut text)?;
    Ok(text)
}

#[derive(Default)]
struct Edges {
    layers: BTreeMap<(Endpoint, Endpoint), Counts>,
    files: BTreeMap<(String, String), Counts>,
    selected: BTreeSet<Chain>,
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
        // Qualification must survive narrowing the report to just one instance.
        let mut paths = BTreeMap::<_, BTreeSet<_>>::new();
        for file in &graph.files {
            let selected = within(&file.path, scope);
            for instance in places.get(&file.path).unwrap_or_default() {
                let chain = instance.chain();
                paths.entry(chain.clone()).or_default().insert(&instance.path);
                if selected {
                    edges.selected.insert(chain);
                }
            }
        }
        let multiple = |chain: &Chain| paths[chain].len() > 1;
        for (source, target, reference) in Ties::references(graph) {
            let from = &graph.files[source.index()].path;
            let to = &graph.files[target.index()].path;
            if !within(from, scope) && !within(to, scope) {
                continue;
            }
            if !scope.is_empty() {
                edges.detail(places, from, to, reference);
            }
            if let (Some(left), Some(right)) = (places.get(from), places.get(to))
                && let Some(pair) = crossing(left, right, multiple)
            {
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
        self.files.entry((from.to_owned(), to.to_owned())).or_default().add(reference);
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
            "\nObserved caller -> dependency (non-test references)\nCounts show references to declarations / references to files only. A link within one layer connects two different instances."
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
    let layout = levels::Layout::new(repo, places, &Ties::of(&repo.graph))?;
    runtime(text, &layout.calls, scope)?;
    let matches = |unit: &&levels::Unit| {
        unit.files.iter().any(|id| within(&repo.graph.files[id.index()].path, scope))
    };
    let mut rows = Rows::new(&layout.units);
    let mut selected: Vec<_> = rows.units.iter().filter(matches).collect();
    if selected.is_empty() {
        writeln!(
            text,
            "No non-test source was parsed here. Check language coverage with `stopslop gaps` before judging dependencies."
        )?;
        return Ok(());
    }
    let context = if scope.is_empty() { "" } else { "whole units, " };
    writeln!(
        text,
        "\nDependency rows ({context}caller -> direct dependencies, starting at row 0 for the lowest level)"
    )?;
    rows.show(text, &mut selected)?;
    while let [unit] = selected.as_slice() {
        if scope.is_empty() || unit.parts.is_empty() {
            break;
        }
        writeln!(text, "\nInside {} (local rows)", rows.label(unit))?;
        rows = Rows::new(&unit.parts);
        selected = rows.units.iter().filter(matches).collect();
        rows.show(text, &mut selected)?;
    }
    Ok(())
}

fn runtime(text: &mut String, calls: &[host::Call<'_>], scope: &str) -> Result<()> {
    let mut links = calls
        .iter()
        .map(|call| call.declaration)
        .filter(|link| within(&link.from, scope) || within(&link.to, scope))
        .peekable();
    if links.peek().is_some() {
        writeln!(text, "\nDeclared runtime calls (excluded from import counts)")?;
    }
    for link in links {
        writeln!(text, "{} {} -> {} via {}", link.line, link.from, link.to, link.via)?;
    }
    Ok(())
}

// Keep sibling indices and name collisions independent of filtering and rank order.
struct Rows<'a> {
    units: &'a [levels::Unit],
    repeated: BTreeSet<&'a str>,
    ambiguous: BTreeSet<(&'a Chain, &'a str)>,
}

impl<'a> Rows<'a> {
    fn new(units: &'a [levels::Unit]) -> Self {
        let names = units.iter().map(|unit| unit.boundary.name.as_str());
        let chains = units.iter().map(|unit| &unit.boundary.chain);
        let ambiguous = duplicates(chains.zip(names.clone()));
        Self { units, repeated: duplicates(names), ambiguous }
    }

    fn label(&self, unit: &levels::Unit) -> String {
        let name = &unit.boundary.name;
        if self.repeated.contains(name.as_str()) { self.caller(unit) } else { name.clone() }
    }

    fn caller(&self, unit: &levels::Unit) -> String {
        let levels::Boundary { chain, instance, name } = &unit.boundary;
        if let Some(path) = instance
            && self.ambiguous.contains(&(chain, name.as_str()))
        {
            return format!("{chain} ({path})");
        }
        match chain.names().last() {
            Some(last) if last.as_str() == name => chain.to_string(),
            Some(_) => format!("{chain} ({name})"),
            None => name.clone(),
        }
    }

    fn show(&self, text: &mut String, selected: &mut [&levels::Unit]) -> Result<()> {
        selected.sort_by_key(|unit| Reverse(unit.rank));
        for unit in selected.iter().take(60) {
            self.row(text, unit)?;
        }
        if selected.len() > 60 {
            writeln!(text, "Showing 60 of {} units. Narrow the path for more.", selected.len())?;
        }
        Ok(())
    }

    fn row(&self, text: &mut String, unit: &levels::Unit) -> Result<()> {
        let level = unit.level.map_or_else(|| "unclassified".to_owned(), |l| l.to_string());
        let name = self.caller(unit);
        write!(text, "{} {level} {name}", unit.rank)?;
        for (i, &id) in unit.uses.iter().enumerate() {
            let target = &self.units[id];
            let warning = match (unit.level, target.level) {
                _ if target.rank == unit.rank => " (cycle)",
                (Some(from), Some(to)) if to > from => " (upward)",
                _ => "",
            };
            let separator = if i == 0 { " -> " } else { ", " };
            write!(text, "{separator}{}{warning}", self.label(target))?;
        }
        writeln!(text)?;
        Ok(())
    }
}

fn within(path: &str, scope: &str) -> bool {
    Path::new(path).starts_with(scope)
}

fn duplicates<T: Copy + Ord>(values: impl Iterator<Item = T>) -> BTreeSet<T> {
    let mut seen = BTreeSet::new();
    values.filter(|&value| !seen.insert(value)).collect()
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Endpoint {
    pub(super) chain: Chain,
    path: Option<spec::Path>,
}

impl Display for Endpoint {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "{}", self.chain)?;
        if let Some(path) = &self.path {
            write!(f, " ({path})")?;
        }
        Ok(())
    }
}

/// Compare concrete enclosures before shortening a chain with only one match.
pub(super) fn crossing(
    from: &[Instance],
    to: &[Instance],
    multiple: impl Fn(&Chain) -> bool,
) -> Option<(Endpoint, Endpoint)> {
    let endpoint = |instance: &Instance| {
        let chain = instance.chain();
        let path = multiple(&chain).then(|| instance.path.clone());
        Endpoint { chain, path }
    };
    let (left, right) =
        from.iter().zip(to).find(|(a, b)| a.path != b.path || a.layer != b.layer)?;
    Some((endpoint(left), endpoint(right)))
}

fn findings(report: &Report, text: &mut String) -> Result<()> {
    writeln!(
        text,
        "Dependency findings: {} open, {} excepted",
        report.findings.len(),
        report.excepted.len()
    )?;
    crate::check::findings(text, &report.findings)?;
    for skipped in &report.unasked {
        writeln!(text, "Skipped {skipped}: requires program access")?;
    }
    Ok(())
}
