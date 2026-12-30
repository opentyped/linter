//! Verify live files and their reviewed evidence before referencing a work product.
use crate::{Artifact, Output, Run, builtin, run::Frozen};
use anyhow::{Context as _, Result, ensure};
use error::Error;
use serde::Deserialize;
use serde_json::Value;
use spec::{Lock, Spec, Stored as _};
use std::{collections::BTreeSet, path::Path};
use store::{
    annotations::{self, Annotation},
    docs,
};

/// Review the files after merging the run into the user's current working tree.
/// Local edits outside the workflow can invalidate the sources a document describes.
pub(crate) fn apply(
    git: &snapshots::Repository,
    frozen: &Frozen,
    base: &str,
    result: &str,
) -> Result<()> {
    let patch = git.changes(base, result)?;
    let mut paths: BTreeSet<_> = patch
        .changed()?
        .into_iter()
        .filter(|p| Path::new(p).starts_with(store::local::PROJECT))
        .collect();
    if paths.is_empty() {
        return patch.apply();
    }
    // A lock-only change still depends on the exact spec the owner reviewed.
    if paths.contains(Spec::FILE) || paths.contains(Lock::FILE) {
        paths.extend([Spec::FILE.to_owned(), Lock::FILE.to_owned()]);
    }
    let files: BTreeSet<_> = git.files(result)?.into_iter().collect();
    patch.apply_checked(|dir| {
        for path in paths.intersection(&files) {
            ensure!(
                source::read_source(dir, path)?.as_deref()
                    == Some(git.file(result, path)?.as_slice()),
                Error::aborted(format!("{path} differs from the reviewed snapshot"))
            );
            review(dir, frozen, path)?;
        }
        Ok(())
    })
}

fn review(dir: &Path, frozen: &Frozen, path: &str) -> Result<()> {
    let key = |folder| path.strip_prefix(folder).and_then(|s| s.strip_prefix('/'));
    if let Some(file) = key(knowledge::FOLDER) {
        let name = file.strip_suffix(".yaml").context(Error::failed_precondition(
            "only working graphs can change during a workflow",
        ))?;
        knowledge::verify(dir, name, None)?;
    } else if let Some(id) = key(docs::FOLDER).and_then(|p| p.strip_suffix(".md")) {
        current(dir, frozen, id, None)?;
    } else if let Some(id) = key(annotations::FOLDER).and_then(|p| p.strip_suffix(".yml")) {
        let note = Annotation::read(dir, id.parse()?)?;
        ensure!(!note.stale, Error::failed_precondition(format!("annotation {id} is stale")));
    }
    Ok(())
}

/// A report identifies one working graph. Copies can have identical revisions and IDs.
pub(super) fn graph(dir: &Path, value: &Value) -> Result<String> {
    let name = match value.get("graph") {
        None => knowledge::MAIN,
        Some(Value::String(name)) => name,
        Some(_) => return Err(Error::invalid_argument("graph must be a string").into()),
    };
    let path = knowledge::path(name)?;
    knowledge::verify(dir, name, Some(value))?;
    Ok(path)
}

pub(super) fn document(
    dir: &Path,
    frozen: &Frozen,
    contract: &Output,
    value: &Value,
) -> Result<String> {
    let id = value.as_str().context(Error::invalid_argument("expected a document ID"))?;
    let template = contract.template.as_deref().context("missing template")?;
    current(dir, frozen, id, Some(template))?;
    Ok(docs::path(id))
}

pub(super) fn current(
    dir: &Path,
    frozen: &Frozen,
    id: &str,
    expected: Option<&str>,
) -> Result<Value> {
    let saved = docs::read(dir, Some(id), None, None, None)?;
    let template = saved["template"].as_str().context("missing document template")?;
    ensure!(
        saved["id"] == id && expected.is_none_or(|t| t == template) && saved["stale"] == false,
        Error::failed_precondition(format!("document {id} needs a current {template} review"))
    );
    let original = frozen.template(template)?;
    ensure!(
        docs::templates(dir, Some(template))? == *original,
        Error::failed_precondition(format!("template {template} changed since start"))
    );
    Ok(saved)
}

/// Before counts come from the frozen baseline. Revisions and after counts come from the checkout.
#[derive(Deserialize)]
struct DocumentCounts<'a> {
    id: &'a str,
    revision: &'a str,
    before: usize,
    after: usize,
}

impl DocumentCounts<'_> {
    fn check(&self, saved: &Value, before: usize) -> Result<()> {
        ensure!(
            self.revision == saved["revision"]
                && self.after == saved["words"]
                && self.before == before,
            Error::failed_precondition(format!(
                "check {}'s revision and word counts against the stage baseline and saved document",
                self.id
            ))
        );
        Ok(())
    }
}

pub(super) fn documents(
    dir: &Path,
    frozen: &Frozen,
    git: &snapshots::Repository,
    base: &str,
    value: &Value,
) -> Result<BTreeSet<String>> {
    let rows = Vec::<DocumentCounts<'_>>::deserialize(&value["documents"]).context(
        Error::invalid_argument("provide a documents array with IDs, revisions and word counts"),
    )?;
    ensure!(
        value["blocked"].as_array().is_some_and(Vec::is_empty),
        Error::failed_precondition("resolve blocked documents or block the assignment")
    );
    let existing: BTreeSet<_> = git.files(base)?.into_iter().collect();
    let mut paths = BTreeSet::new();
    for row in rows {
        let saved = current(dir, frozen, row.id, None)?;
        let path = docs::path(row.id);
        let before = if existing.contains(&path) {
            docs::Markdown::words(std::str::from_utf8(&git.file(base, &path)?)?)?
        } else {
            0
        };
        row.check(&saved, before)?;
        ensure!(
            paths.insert(path),
            Error::invalid_argument(format!("duplicate review of {}", row.id))
        );
    }
    Ok(paths)
}

pub(super) fn annotations(
    dir: &Path,
    run: &Run,
    value: &Value,
    baseline: &BTreeSet<String>,
) -> Result<BTreeSet<String>> {
    let ids = Vec::<i64>::deserialize(value)
        .context(Error::invalid_argument("expected an array of annotation IDs"))?;
    let mut paths = BTreeSet::new();
    for id in ids {
        let path = annotations::path(id);
        let note = Annotation::read(dir, id)?;
        ensure!(!note.stale, Error::failed_precondition(format!("annotation {id} is stale")));
        if !baseline.contains(&path) {
            let run_id = run.header.id;
            ensure!(
                note.content.workflow_id == Some(run_id),
                Error::failed_precondition(format!("link new annotation {id} to run {run_id}"))
            );
        }
        check_group(&run.header.name, &note.content.group)?;
        ensure!(paths.insert(path), Error::invalid_argument("duplicate annotation"));
    }
    Ok(paths)
}

fn check_group(workflow: &str, group: &str) -> Result<()> {
    let layers: &[&str] = match workflow {
        builtin::PACKAGES => &["std", "external"],
        builtin::DISCOVERY => &["review"],
        _ => return Ok(()),
    };
    let (layer, concept) =
        group.split_once('/').context(Error::invalid_argument("annotations need layer/concept"))?;
    crate::paths::identifier("concept", concept, 1)?;
    ensure!(
        layers.contains(&layer),
        Error::invalid_argument(format!("unexpected group {group} in {workflow}"))
    );
    Ok(())
}

pub(crate) fn latest<'a>(run: &'a Run, id: &str, name: &str) -> Option<&'a Artifact> {
    run.stages
        .iter()
        .rev()
        .flat_map(|stage| stage.contributions().rev())
        .flat_map(|group| group.tasks.iter().rev())
        .filter(|task| task.task == id)
        .find_map(|task| task.accepted()?.outputs.iter().find(|a| a.name == name))
}

#[test]
fn copied_graph_reports() -> Result<()> {
    use knowledge::{Edit, GraphRequest};
    use serde_json::json;

    let checkout = tempfile::tempdir()?;
    let root = checkout.path();
    let quote = "A reader borrows a copy.";
    store::resources::Resource::open(root, docs::path("goal"))?
        .save(&format!("---\ntemplate: goal\ndirectory: .\n---\n{quote}\n"))?;
    let edit = json!({"revision":"new","claims":[{
        "triple":{"subject":"reader","predicate":"borrow","object":"copy"},
        "source":{"quote":quote}
    }]});
    let saved = Edit::Graph(serde_json::from_value(edit)?).save(root)?;
    let copy = json!({"action":"copy","name":"Library desk","revision":saved.revision});
    let copied = serde_json::from_value::<GraphRequest>(copy)?.apply(root, true)?;
    assert_eq!(copied.revision, saved.revision);

    let mut report = json!({"revision":saved.revision,"assertions":saved.assertions});
    assert_eq!(graph(root, &report)?, knowledge::path(knowledge::MAIN)?);
    report["graph"] = json!(copied.graph);
    assert_eq!(graph(root, &report)?, knowledge::path(&copied.graph)?);

    let change = json!({"graph":copied.graph,"revision":saved.revision,"questions":["Due date?"]});
    Edit::Graph(serde_json::from_value(change)?).save(root)?;
    graph(root, &report).unwrap_err();
    for invalid in [Value::Null, json!(42), json!("../main")] {
        report["graph"] = invalid;
        graph(root, &report).unwrap_err();
    }
    Ok(())
}
