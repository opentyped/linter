//! Reconcile package evidence from the Git-covered inventory through the final decisions.
use super::{
    approval::Review,
    citations::{self, Citations, Span},
};
use crate::Kind;
use anyhow::{Context as _, Result};
use error::{Error, bail, ensure};
use serde::Deserialize as _;
use serde_json::Value;
use std::{
    borrow::Cow,
    collections::{BTreeMap, BTreeSet},
    path::Path,
};
use store::annotations::Annotation;

type Files<'a> = BTreeSet<&'a str>;
type Signature<'a> = (&'a str, &'a str);
// Plans use the original span as the key. Full reviews use the verified note ID.
type Evidence<'a> = BTreeMap<Cow<'a, str>, Candidate<'a>>;

/// Only tasks that verify project evidence need a checkout.
pub(super) fn check<'a>(
    task: &str,
    outputs: &BTreeMap<String, Value>,
    review: impl FnOnce() -> Result<Review<'a>>,
) -> Result<()> {
    let output = |name: &str| {
        outputs
            .get(name)
            .with_context(|| Error::invalid_argument(format!("packages requires {name}")))
    };
    let defaults = crate::Library::released()?;
    match task {
        id if defaults.declares(id, "inventory", Kind::Data) => {
            let review = review()?;
            let inventory = output("inventory")?;
            let counts = output("counts")?;
            Inventory::read(inventory)?.verify(review.dir, counts)
        }
        id if defaults.declares(id, "ledger", Kind::Data) => ledger(&review()?, output("ledger")?),
        id if defaults.declares(id, "notes", Kind::Annotations) => {
            let review = review()?;
            let ledger = previous(&review, "ledger")?;
            let pending = Pending::new(&ledger, output("notes")?)?;
            pending.annotations(review.dir, output("targets")?)?;
            Ok(())
        }
        id if defaults.declares(id, "proposals", Kind::Data) => {
            extraction(&review()?, output("proposals")?)
        }
        _ => Ok(()),
    }
}

fn previous(review: &Review<'_>, name: &str) -> Result<Value> {
    let kind = if name == "notes" { Kind::Annotations } else { Kind::Data };
    review
        .run
        .evidence(name, kind)?
        .with_context(|| Error::failed_precondition(format!("missing {name}")))?
        .read_json(&review.project.root)
}

fn rows<'a>(data: &'a Value, key: &str) -> Result<&'a [Value]> {
    data[key]
        .as_array()
        .map(Vec::as_slice)
        .with_context(|| Error::invalid_argument(format!("expected {key} list")))
}

fn text<'a>(data: &'a Value, key: &str) -> Result<&'a str> {
    data[key]
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .with_context(|| Error::invalid_argument(format!("expected nonempty {key}")))
}

fn resolved(data: &Value, fields: &[&str]) -> Result<()> {
    for field in fields {
        ensure!(
            rows(data, field)?.is_empty(),
            InvalidArgument,
            "resolve package evidence in {field}"
        );
    }
    Ok(())
}

fn signature(row: &Value) -> Result<Signature<'_>> {
    let symbol = text(row, "symbol")?;
    ensure!(symbol.trim() == symbol, InvalidArgument, "unexpected space around {symbol}");
    Ok((symbol, text(row, "range")?))
}

// Coverage has reconciled the files against Git. Charge each to a single package.
struct Inventory<'a> {
    missing: Files<'a>,
    owners: BTreeMap<&'a str, Files<'a>>,
    exclusions: Vec<&'a str>,
}

impl<'a> Inventory<'a> {
    fn read(data: &'a Value) -> Result<Self> {
        resolved(data, &["gaps"])?;
        let mut inventory = Self {
            exclusions: Vec::deserialize(&data["exclusions"])?,
            missing: super::checks::paths(crate::Check::Coverage, data)?.into_iter().collect(),
            owners: BTreeMap::new(),
        };
        for row in rows(data, "owners")? {
            inventory.assign(row)?;
        }
        Ok(inventory)
    }

    fn assign(&mut self, row: &'a Value) -> Result<()> {
        let owner = text(row, "path")?;
        text(row, "domain")?;
        text(row, "purpose")?;
        let paths = self.owners.entry(owner).or_default();
        for path in Vec::<&str>::deserialize(&row["paths"])? {
            ensure!(self.missing.contains(path), InvalidArgument, "unknown owner file {path}");
            ensure!(paths.insert(path), InvalidArgument, "repeated file {path} in {owner}");
        }
        Ok(())
    }

    fn take_files<'b>(&mut self, package: &'b Value) -> Result<Citations<'b>> {
        let name = text(package, "package")?;
        let paths = self.owners.remove(name).with_context(|| {
            Error::invalid_argument(format!("missing owner or duplicate package {name}"))
        })?;
        let files = package_files(package, &paths)?;
        for &path in files.keys() {
            let under = name == "." || Path::new(path).starts_with(name);
            ensure!(under, InvalidArgument, "{path} is outside package {name}");
            ensure!(self.missing.remove(path), InvalidArgument, "file counted twice: {path}");
        }
        Ok(files)
    }

    fn verify(mut self, dir: &Path, counts: &Value) -> Result<()> {
        for package in rows(counts, "packages")? {
            let files = self.take_files(package)?;
            citations::definitions(dir, &files, &self.exclusions)?;
        }
        if let Some(path) = self.missing.first() {
            bail!(InvalidArgument, "missing signature count or reason for {path}");
        }
        Ok(())
    }
}

fn signatures(package: &Value) -> Result<BTreeSet<Signature<'_>>> {
    let mut seen = BTreeSet::new();
    for row in rows(package, "signatures")? {
        let (symbol, range) = signature(row)?;
        ensure!(
            seen.insert((symbol, range)),
            InvalidArgument,
            "duplicate signature {symbol} at {range}"
        );
    }
    Ok(seen)
}

fn package_files<'a>(package: &'a Value, paths: &Files<'_>) -> Result<Citations<'a>> {
    let mut files = Citations::new();
    for (symbol, range) in signatures(package)? {
        let span = Span::parse(range)?;
        ensure!(
            span.label.is_none() && paths.contains(span.path),
            InvalidArgument,
            "signature outside package or labelled: {range}"
        );
        files.entry(span.path).or_default().push((span, symbol));
    }
    account_for_others(&package["without_signatures"], paths, &mut files)?;
    ensure!(!files.is_empty(), InvalidArgument, "package counts need files");
    Ok(files)
}

fn account_for_others<'a>(
    others: &'a Value,
    paths: &Files<'_>,
    files: &mut Citations<'a>,
) -> Result<()> {
    let Some(reasons) = others.as_object() else { return Ok(()) };
    for path in reasons.keys() {
        text(others, path)?;
        let uncounted = paths.contains(path.as_str()) && files.insert(path, Vec::new()).is_none();
        ensure!(uncounted, InvalidArgument, "unexpected file without signatures: {path}");
    }
    Ok(())
}

fn ledger(review: &Review<'_>, ledger: &Value) -> Result<()> {
    resolved(ledger, &["gaps"])?;
    let counts = previous(review, "counts")?;
    let mut remaining = BTreeSet::new();
    for package in rows(&counts, "packages")? {
        remaining.extend(signatures(package)?);
    }
    for row in rows(ledger, "signatures")? {
        verdict(row, &mut remaining)?;
    }
    if let Some((symbol, range)) = remaining.first() {
        bail!(InvalidArgument, "missing signature {symbol} at {range}");
    }
    let spans = candidates(ledger)?.into_values().map(|item| item.span);
    citations::operations(review.dir, spans)
}

fn verdict<'a>(row: &'a Value, remaining: &mut BTreeSet<Signature<'a>>) -> Result<()> {
    let (symbol, range) = signature(row)?;
    ensure!(
        remaining.remove(&(symbol, range)),
        InvalidArgument,
        "unknown or repeated signature {symbol} at {range}"
    );
    text(row, "owner")?;
    text(row, "layer")?;
    text(row, "verdict")?;
    Ok(())
}

fn candidates(ledger: &Value) -> Result<Evidence<'_>> {
    let mut groups = Evidence::new();
    for row in rows(ledger, "signatures")? {
        let range = text(row, "range")?;
        let outer = Span::parse(range)?;
        for operation in rows(row, "operations")? {
            let (key, item) = Candidate::read(operation, outer, range)?;
            let repeated = groups.insert(key.into(), item);
            ensure!(repeated.is_none(), InvalidArgument, "duplicate candidate {key}");
        }
    }
    Ok(groups)
}

struct Candidate<'a> {
    span: Span<'a>,
    group: &'a str,
}

impl<'a> Candidate<'a> {
    fn read(operation: &'a Value, outer: Span<'_>, range: &str) -> Result<(&'a str, Self)> {
        let key = text(operation, "span")?;
        let span = Span::parse(key)?;
        ensure!(outer.contains(span), InvalidArgument, "candidate {key} outside {range}");
        text(operation, "contract")?;
        text(operation, "destination")?;
        text(operation, "example")?;
        Ok((key, Self { span, group: text(operation, "group")? }))
    }

    fn verify(&self, note: &Annotation, link: &Value, key: &str) -> Result<()> {
        let id = note.content.id;
        let group = self.group;
        ensure!(
            !note.stale
                && note.content.group == group
                && link.get("group").is_none_or(|value| value == group)
                && self.span.matches(&note.content.range),
            InvalidArgument,
            "note {id} must cover {key} in {group}"
        );
        Ok(())
    }
}

struct Pending<'a> {
    ids: BTreeSet<i64>,
    targets: Evidence<'a>,
}

impl<'a> Pending<'a> {
    fn new(ledger: &'a Value, notes: &Value) -> Result<Self> {
        let ids = BTreeSet::<i64>::deserialize(notes)?;
        ensure!(
            notes.as_array().is_some_and(|list| list.len() == ids.len()),
            InvalidArgument,
            "duplicate annotation ID"
        );
        Ok(Self { ids, targets: candidates(ledger)? })
    }

    fn match_note(&mut self, dir: &Path, link: &Value) -> Result<(i64, Candidate<'a>)> {
        let key = text(link, "target")?;
        let id = link["id"].as_i64().context(Error::invalid_argument("expected annotation ID"))?;
        ensure!(self.ids.remove(&id), InvalidArgument, "unlisted or repeated note {id}");
        let candidate = self.targets.remove(key).with_context(|| {
            Error::invalid_argument(format!("unknown or repeated target {key}"))
        })?;
        candidate.verify(&Annotation::read(dir, id)?, link, key)?;
        Ok((id, candidate))
    }

    fn annotations(mut self, dir: &Path, targets: &Value) -> Result<Evidence<'a>> {
        resolved(targets, &["unresolved", "omitted"])?;
        let mut evidence = Evidence::new();
        for link in rows(targets, "links")? {
            let (id, candidate) = self.match_note(dir, link)?;
            evidence.insert(id.to_string().into(), candidate);
        }
        if let Some(key) = self.targets.keys().next() {
            bail!(InvalidArgument, "missing annotation for {key}");
        }
        ensure!(self.ids.is_empty(), InvalidArgument, "every submitted note needs a target");
        Ok(evidence)
    }
}

fn evidence<'a>(review: &Review<'_>, ledger: &'a Value) -> Result<Evidence<'a>> {
    if review.run.header.mode == "plan" {
        return candidates(ledger);
    }
    let notes = previous(review, "notes")?;
    let targets = previous(review, "targets")?;
    Pending::new(ledger, &notes)?.annotations(review.dir, &targets)
}

fn extraction(review: &Review<'_>, proposals: &Value) -> Result<()> {
    let ledger = previous(review, "ledger")?;
    let mut remaining = evidence(review, &ledger)?;
    for group in rows(proposals, "groups")? {
        decision(group, &mut remaining)?;
    }
    if let Some(key) = remaining.keys().next() {
        bail!(InvalidArgument, "missing extraction decision for {key}");
    }
    Ok(())
}

fn decision(group: &Value, remaining: &mut Evidence<'_>) -> Result<()> {
    let concept = text(group, "concept")?;
    let evidence = Vec::<&str>::deserialize(&group["evidence"])?;
    ensure!(!evidence.is_empty(), InvalidArgument, "{concept} needs evidence");
    let mut consumers = BTreeSet::new();
    for caller in Vec::<&str>::deserialize(&group["consumers"])? {
        ensure!(consumers.insert(caller.trim()), InvalidArgument, "repeated consumer {caller}");
    }
    for key in evidence {
        let actual = remaining.remove(key).map(|item| item.group);
        ensure!(actual == Some(concept), InvalidArgument, "unknown, repeated or misplaced {key}");
    }
    Ok(())
}
