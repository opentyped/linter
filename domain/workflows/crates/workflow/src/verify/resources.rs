//! Verify live files and their reviewed evidence before referencing a work product.
use crate::{Catalog, Kind, Output, Run, run::Frozen};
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
    run: &Run,
    result: &str,
) -> Result<()> {
    let patch = git.changes(&run.baseline, result)?;
    let paths = project_files(patch.changed()?);
    if paths.is_empty() && super::graph::Report::latest_change(run)?.is_none() {
        return patch.apply();
    }
    let files: BTreeSet<_> = git.files(result)?.into_iter().collect();
    patch.apply_checked(|dir| {
        super::graph::verify_design(git.root(), run, dir)?;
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

fn project_files(changed: Vec<String>) -> BTreeSet<String> {
    let mut paths: BTreeSet<_> =
        changed.into_iter().filter(|p| Path::new(p).starts_with(store::local::PROJECT)).collect();
    // A lock-only change still depends on the exact spec the owner reviewed.
    if paths.contains(Spec::FILE) || paths.contains(Lock::FILE) {
        paths.extend([Spec::FILE.to_owned(), Lock::FILE.to_owned()]);
    }
    paths
}

fn review(dir: &Path, frozen: &Frozen, path: &str) -> Result<()> {
    verify_definition(dir, path)?;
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

/// Check independently versioned resources both on submission and after the final merge.
pub(super) fn verify_change(dir: &Path, path: &str) -> Result<()> {
    ensure!(
        !store::local::is_internal(Path::new(path)),
        Error::failed_precondition("private runtime data cannot be published")
    );
    if path == ".stopslop/.gitignore" {
        let file = dir.join(path);
        ensure!(
            file.symlink_metadata()?.is_file()
                && store::local::protects_runtime(&std::fs::read_to_string(file)?),
            Error::failed_precondition("keep /local/ ignored in .stopslop/.gitignore")
        );
    }
    verify_definition(dir, path)
}

fn verify_definition(dir: &Path, path: &str) -> Result<()> {
    let Some((folder, file)) = path.rsplit_once('/') else { return Ok(()) };
    if matches!(folder, knowledge::ONTOLOGIES | knowledge::FLOWS) {
        let name = file.strip_suffix(".yaml").context(Error::failed_precondition(
            "only named YAML definitions can change during a workflow",
        ))?;
        if folder == knowledge::ONTOLOGIES {
            knowledge::verify_ontology(dir, name)?;
        } else {
            knowledge::verify_flow(dir, name)?;
        }
    }
    Ok(())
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
    let defaults = Catalog::builtin()?;
    let Some(flow) = defaults.workflows.iter().find(|f| f.id == workflow) else {
        return Ok(());
    };
    let layers: &[&str] = if flow.package_review(&defaults.tasks) {
        &["std", "external"]
    } else if flow.produces(&defaults.tasks, "inventory", Kind::Data) {
        &["review"]
    } else {
        return Ok(());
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

#[test]
fn copied_graph_reports() -> Result<()> {
    use super::graph::verify as graph;
    use knowledge::{Edit, FlowEdit, GraphRequest, OntologyEdit};
    use serde_json::json;
    use store::resources::Resource;

    let checkout = tempfile::tempdir()?;
    let root = checkout.path();
    let quote = "A reader requests a copy.";
    Resource::open(root, docs::path("goal"))?
        .save(&format!("---\ntemplate: goal\ndirectory: .\n---\n{quote}\n"))?;
    let vocabulary = json!({"ontology":"lending","revision":"new","definition":{
        "description":"Who requests a copy?",
        "construction":"Connect each reader to the copy they request.",
        "types":{"Reader":{"description":"A borrower"},"Copy":{"description":"A book copy"}},
        "relations":[{"from":"Reader","verb":"request","to":"Copy"}]
    }});
    serde_json::from_value::<OntologyEdit>(vocabulary)?.save(root)?;
    let setup = json!({"action":"create","name":"loans","ontology":"lending",
        "purpose":"Identify who may request a book"});
    let loans = serde_json::from_value::<GraphRequest>(setup)?.apply(root, true)?;
    let edit = json!({"graph":loans.graph,"revision":loans.revision,
        "entities":{"reader":{"type":"Reader"},"copy":{"type":"Copy"}},
        "claims":[{"triple":{"subject":"reader","predicate":"request","object":"copy"},
            "source":{"quote":quote}}]});
    let facts = Edit::Graph(serde_json::from_value(edit)?).save(root)?;
    let overview =
        json!({"graph":loans.graph,"revision":facts.revision,"overview":facts.assertions});
    let saved = Edit::Graph(serde_json::from_value(overview)?).save(root)?;
    let order = "A reader requests a copy. The library desk confirms the request.";
    Resource::open(root, docs::path("procedure"))?
        .save(&format!("---\ntemplate: goal\ndirectory: .\n---\n{order}\n"))?;
    let mut flow = json!({"name":"Borrow","revision":"new",
        "source":{"document":"procedure","quote":order},"definition":{
        "description":"Request a copy","start":"ask","initial":{},
        "scenarios":{"First request":{}},"steps":{"ask":{
            "node":{"graph":loans.graph,"entity":"reader"},"exit":{"end":"Requested"}
        }}
    }});
    let procedure = serde_json::from_value::<FlowEdit>(flow.clone())?.save(root)?;
    let copy = json!({"action":"copy","graph":loans.graph,
        "name":"Library desk","revision":saved.revision});
    let copied = serde_json::from_value::<GraphRequest>(copy)?.apply(root, true)?;
    assert_eq!(copied.revision, saved.revision);

    let mut report = json!({"revision":saved.revision,"overview":facts.assertions});
    graph(root, &report).unwrap_err();
    report["graph"] = json!(loans.graph);
    let declared = graph(root, &report)?;
    assert!(declared.contains(&knowledge::path(&loans.graph)?));
    let definition = format!("{}/lending.yaml", knowledge::ONTOLOGIES);
    assert!(declared.contains(&definition));
    verify_definition(root, &definition)?;
    knowledge::verify(root, &copied.graph, Some(&report)).unwrap_err();
    report["graph"] = json!(copied.graph);
    assert!(graph(root, &report)?.contains(&knowledge::path(&copied.graph)?));

    let row = json!({"flow":"Borrow","scenario":"First request","outcome":"Requested"});
    let mut behavior = json!({"graph":loans.graph,"revision":saved.revision,"outcomes":[row]});
    let path = format!("{}/Borrow.yaml", knowledge::FLOWS);
    assert!(graph(root, &behavior)?.contains(&path));
    verify_definition(root, &path)?;
    behavior["outcomes"][0]["outcome"] = json!("Approved");
    graph(root, &behavior).unwrap_err();
    behavior["outcomes"] = json!([row, row]);
    graph(root, &behavior).unwrap_err();
    behavior["outcomes"] = json!([]);
    graph(root, &behavior).unwrap_err();
    behavior["graph"] = json!(copied.graph);
    behavior["no_flow_reason"] = json!("The flow still visits the original graph.");
    assert!(!graph(root, &behavior)?.contains(&path));

    // The same graph revision now participates in a changed, cross-graph procedure.
    flow["revision"] = json!(procedure.revision);
    let steps = &mut flow["definition"]["steps"];
    steps["ask"]["exit"] = json!({"next":"confirm"});
    steps["confirm"] = json!({
        "node":{"graph":copied.graph,"entity":"copy"},"exit":{"end":"Confirmed"}
    });
    serde_json::from_value::<FlowEdit>(flow)?.save(root)?;
    graph(root, &behavior).unwrap_err();
    let mut replay = json!({"graph":copied.graph,"revision":saved.revision,"outcomes":[row]});
    graph(root, &replay).unwrap_err();
    replay["outcomes"][0]["outcome"] = json!("Confirmed");
    assert!(graph(root, &replay)?.contains(&path));

    let change = json!({"graph":copied.graph,"revision":saved.revision,"questions":["Due date?"]});
    Edit::Graph(serde_json::from_value(change)?).save(root)?;
    graph(root, &report).unwrap_err();
    for invalid in [Value::Null, json!(42), json!("../loans")] {
        report["graph"] = invalid;
        graph(root, &report).unwrap_err();
    }
    Resource::open(root, docs::path("procedure"))?.remove()?;
    verify_definition(root, &path).unwrap_err();
    knowledge::verify(root, &loans.graph, None).unwrap_err();
    Ok(())
}
