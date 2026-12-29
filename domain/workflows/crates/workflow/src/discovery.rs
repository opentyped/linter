//! Reconcile the discovery record with the working tree and the evidence it cites.
use crate::{
    Task,
    definition::identifier,
    design::{ANNOTATIONS, DISCOVERY},
    setup,
};
use anyhow::{Context as _, Result, bail, ensure};
use error::Error;
use hash::Sha256;
use source::{Entry, Repository};
use std::{collections::BTreeSet, path::Path, str::Lines};
use store::annotations::Annotation;

pub(super) const ANNOTATE: &str = "Use review/<concept>, the reviewed source revision and this run's workflow_id for new notes. Keep earlier links. Submit the coverage record shown below.";
pub(super) const REPORT: &str = "Reconcile findings and gaps. Cite the saved coverage in full mode. In plan mode give source ranges and leave annotations unchanged.";

const NOTES: &str = "

Count all Git-visible files. Explain gaps or write Gaps: none. After Findings, list each unseen file on an Omit line. This run's notes count automatically. Add a Reuse line for each earlier ID. Use Findings: 0 if clear. Here one note is new and one is reused.

```
Reviewed: 6/7
Gaps: Archived prices could not be decoded.
Findings: 2
Omit: archive/prices.csv
Reuse: #7
```";

const FULL: &str = "

Reference the saved record and give the result and first repair on one Report line.

```
Evidence: change/annotations
Report: A $60 refund succeeds against $40. Check the balance before issuing credit.
```";

const PLAN: &str = "

Count all Git-visible files. Explain gaps or write Gaps: none. After Findings, list each unseen file as Omit: path. Give one inclusive range per finding, none for Findings: 0. End with a one-line report.

```
Reviewed: 7/7
Gaps: none
Findings: 1
Range: orders/refund.rs:18-21
Report: A $60 refund succeeds against $40. Check the balance before issuing credit.
```";

pub(super) fn add_instructions(name: &str, mode: &str, task: &mut Task) {
    let record = match (name, mode, task.id.as_str()) {
        (DISCOVERY, "full", ANNOTATIONS) => NOTES,
        (DISCOVERY, "full", setup::REPORT) => FULL,
        (DISCOVERY, "plan", setup::REPORT) => PLAN,
        _ => return,
    };
    task.goal.push_str(record);
}

fn invalid(message: impl Into<String>) -> Error {
    Error::invalid_argument(message).at("note")
}

fn field<'a>(line: Option<&'a str>, label: &str) -> Result<&'a str> {
    line.and_then(|s| s.strip_prefix(label))
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .with_context(|| invalid(format!("expected {label} followed by a value")))
}

// A full review cites the earlier annotation record. Plans carry evidence in the report.
pub(super) fn submission(
    mode: &str,
    task: &str,
    note: &str,
    finished: bool,
) -> Result<Option<&'static str>> {
    if mode == "full" && task == setup::REPORT {
        report(note)?;
    }
    let required = finished || matches!(task, ANNOTATIONS | setup::REPORT);
    Ok(match mode {
        "full" => required.then_some(ANNOTATIONS),
        "plan" => required.then_some(setup::REPORT),
        _ => None,
    })
}

fn report(note: &str) -> Result<()> {
    let mut lines = note.trim().lines();
    ensure!(
        lines.next() == Some("Evidence: change/annotations"),
        invalid("cite Evidence: change/annotations before the report")
    );
    field(lines.next(), "Report:")?;
    ensure!(lines.next().is_none(), invalid("use a single Report: line"));
    Ok(())
}

pub(super) fn verify(
    root: &Path,
    note: &str,
    run: i64,
    plan: bool,
    notes: impl FnOnce(&BTreeSet<i64>) -> Result<Vec<Annotation>>,
) -> Result<String> {
    let mut lines = note.trim().lines();
    let reviewed = field(lines.next(), "Reviewed:")?;
    let gaps = field(lines.next(), "Gaps:")?;
    let findings = field(lines.next(), "Findings:")?
        .parse::<usize>()
        .context(invalid("give a nonnegative Findings count"))?;
    if plan {
        field(lines.next_back(), "Report:")?;
    }
    let record = DiscoveryRecord::read(lines, plan)?;
    let files = record.inventory(root)?;
    record.coverage(files.len(), reviewed, gaps)?;
    let evidence = if plan {
        record.sources(root, &files)?
    } else {
        record.annotations(run, notes(&record.reused)?)?
    };
    ensure!(
        evidence.len() == findings,
        invalid(format!(
            "Findings: {findings} does not match the {} verified notes or ranges",
            evidence.len()
        ))
    );
    Ok(Sha256::of_parts(files.iter().chain(&evidence).map(String::as_bytes)).to_string())
}

#[derive(Default)]
struct DiscoveryRecord<'a> {
    omitted: BTreeSet<&'a str>,
    reused: BTreeSet<i64>,
    ranges: BTreeSet<(&'a str, usize, usize)>,
}

impl<'a> DiscoveryRecord<'a> {
    fn read(lines: Lines<'a>, plan: bool) -> Result<Self> {
        let mut record = Self::default();
        for line in lines {
            let added = match line.split_once(':') {
                Some(("Omit", path)) => record.omitted.insert(path.trim()),
                Some(("Reuse", id)) if !plan => record.reused.insert(annotation_id(id)?),
                Some(("Range", target)) if plan => record.ranges.insert(range(target.trim())?),
                _ => bail!(invalid("expected one Omit or evidence line per entry")),
            };
            ensure!(added, invalid(format!("duplicate discovery entry: {line}")));
        }
        Ok(record)
    }

    fn inventory(&self, root: &Path) -> Result<BTreeSet<String>> {
        let entries = Repository::open(root)?.entries(root)?;
        let mut files: BTreeSet<_> = entries
            .all
            .iter()
            .filter_map(Entry::file)
            .filter(|path| !store::local::is_internal(Path::new(path)))
            .map(str::to_owned)
            .collect();
        for &path in &self.omitted {
            ensure!(files.remove(path), invalid(format!("unknown omitted file: {path}")));
        }
        Ok(files)
    }

    fn coverage(&self, count: usize, reviewed: &str, gaps: &str) -> Result<()> {
        let total = count + self.omitted.len();
        let expected = format!("{count}/{total}");
        ensure!(
            reviewed == expected,
            invalid(format!("expected Reviewed: {expected} for this inventory and omissions"))
        );
        ensure!(total == 0 || count > 0, invalid("review at least one file"));
        ensure!(
            self.omitted.is_empty() || !gaps.eq_ignore_ascii_case("none"),
            invalid("explain omitted files in Gaps")
        );
        Ok(())
    }

    fn annotations(&self, run: i64, notes: Vec<Annotation>) -> Result<Vec<String>> {
        let mut missing = self.reused.clone();
        let mut revisions = Vec::new();
        for note in notes {
            self.check(&note)?;
            if note.content.workflow_id != Some(run) {
                missing.remove(&note.content.id);
            }
            revisions.push(note.revision);
        }
        ensure!(missing.is_empty(), invalid(format!("unknown or already linked IDs: {missing:?}")));
        Ok(revisions)
    }

    fn check(&self, note: &Annotation) -> Result<()> {
        let id = note.content.id;
        let group = &note.content.group;
        ensure!(
            group.starts_with("review/") && identifier("group", group, 2).is_ok(),
            invalid(format!("annotation #{id} needs a review/<concept> group"))
        );
        ensure!(!note.stale, Error::failed_precondition(format!("annotation #{id} is stale")));
        let path = &note.content.range.path;
        let omitted =
            self.omitted.iter().any(|file| path == "." || Path::new(file).starts_with(path));
        ensure!(!omitted, invalid(format!("annotation #{id} covers an omitted file")));
        Ok(())
    }

    fn sources(&self, root: &Path, files: &BTreeSet<String>) -> Result<Vec<String>> {
        let mut revisions = Vec::new();
        for &(path, start, end) in &self.ranges {
            ensure!(files.contains(path), invalid(format!("range needs a reviewed file: {path}")));
            let bytes = source::read_source(root, path)?
                .with_context(|| invalid(format!("unavailable source: {path}")))?;
            let text = str::from_utf8(&bytes)
                .context(invalid(format!("cannot review {path} as UTF-8")))?;
            ensure!(
                !text.contains('\0') && text.lines().count() >= end,
                invalid(format!("invalid source range: {path}:{start}-{end}"))
            );
            revisions.push(Sha256::of(&bytes).to_string());
        }
        Ok(revisions)
    }
}

fn annotation_id(value: &str) -> Result<i64> {
    value
        .trim()
        .strip_prefix('#')
        .and_then(|id| id.parse().ok())
        .filter(|id| *id > 0)
        .context(invalid("expected Reuse: #7 with a positive annotation ID"))
}

fn range(target: &str) -> Result<(&str, usize, usize)> {
    let problem = || invalid("use Range: path:start-end with inclusive lines starting at 1");
    let (path, lines) = target.rsplit_once(':').with_context(problem)?;
    let (first, last) = lines.split_once('-').with_context(problem)?;
    let start = first.parse().with_context(problem)?;
    let end = last.parse().with_context(problem)?;
    ensure!(start > 0 && end >= start, problem());
    Ok((path, start, end))
}
