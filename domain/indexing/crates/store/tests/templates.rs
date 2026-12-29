//! Project templates share a catalog with the portable defaults.
use anyhow::{Context as _, Result};
use rusqlite::Connection;
use serde_json::{Value, json};
use std::{fs, path::Path, sync::Barrier, thread};
use store::docs::{self, CreateTemplate, Input};

fn seed(root: &Path) -> Result<Vec<String>> {
    fs::create_dir_all(root.join("stopslop"))?;
    let mut db = Connection::open(root.join("stopslop/stopslop.db"))?;
    let tx = db.transaction()?;
    let added = docs::seed_in(&tx)?;
    tx.commit()?;
    Ok(added)
}

fn outline() -> CreateTemplate {
    CreateTemplate {
        id: "design-review".into(),
        description: "Record a decision.".into(),
        starter: "# Decision\n## Options\n## Choice\n".into(),
        sections: vec!["Options".into(), "Choice".into()],
        rules: vec!["Compare tradeoffs under the same workload.".into()],
        max_chars: Some(64),
    }
}

#[test]
fn project_outline_survives_reseed_and_requires_filled_sections_on_save() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    docs::create_template(root, outline()).unwrap_err();
    seed(root)?;
    let created = serde_json::to_value(docs::create_template(root, outline())?)?;
    assert_eq!(created["max_chars"], 64);
    assert_eq!(created["rules"], json!(outline().rules));
    for id in ["design-review", "note"] {
        let before = docs::templates(root, Some(id))?;
        let duplicate =
            CreateTemplate { id: id.into(), description: "Replacement".into(), ..outline() };
        let error = docs::create_template(root, duplicate).unwrap_err();
        assert!(error.to_string().contains("already exists"));
        assert_eq!(docs::templates(root, Some(id))?, before);
    }
    assert!(seed(root)?.is_empty());
    assert_eq!(docs::templates(root, Some("design-review"))?, created);
    let save = |body: String| {
        docs::save(
            root,
            Input {
                id: "decision".into(),
                template: outline().id,
                body,
                files: vec![],
                location: None,
                folders: vec![],
                workflow_id: None,
                revision: None,
            },
        )
    };
    save(outline().starter).unwrap_err();
    let filled = "# Decision\n## Options\nA or B\n## Choice\nA";
    save(format!("{filled}{}", "x".repeat(64))).unwrap_err();
    save(filled.into())?;
    Ok(())
}

#[test]
fn optional_fields_default_to_project_outline_limits() -> Result<()> {
    let dir = tempfile::tempdir()?;
    seed(dir.path())?;
    let input = serde_json::from_value(json!({
        "id":"memo", "description":"Project memo", "starter":"# Memo"
    }))?;
    let template = serde_json::to_value(docs::create_template(dir.path(), input)?)?;
    assert_eq!(template["sections"], json!([]));
    assert_eq!(template["rules"], json!([]));
    assert_eq!(template["max_chars"], 100_000);
    assert_eq!(template["min_files"], 0);
    assert_eq!(template["max_files"], 100);
    assert_eq!(template["folder_allowed"], true);
    Ok(())
}

#[test]
fn invalid_outlines_leave_the_catalog_unchanged() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    seed(root)?;
    let before: Value = docs::templates(root, None)?;
    for input in [
        CreateTemplate { id: "bad/id".into(), ..outline() },
        CreateTemplate { description: " ".into(), ..outline() },
        CreateTemplate { max_chars: Some(0), ..outline() },
        CreateTemplate { max_chars: Some(100_001), ..outline() },
        CreateTemplate { max_chars: Some(5), ..outline() },
        CreateTemplate { rules: vec![" ".into()], ..outline() },
        CreateTemplate { rules: vec!["One".into(), "One".into()], ..outline() },
        CreateTemplate { rules: vec!["Two\nlines".into()], ..outline() },
        CreateTemplate { rules: vec!["é".repeat(1001)], ..outline() },
        CreateTemplate { rules: (0..101).map(|i| i.to_string()).collect(), ..outline() },
        CreateTemplate { sections: vec![String::new()], ..outline() },
        CreateTemplate { sections: vec!["Options".into(), "Options".into()], ..outline() },
        CreateTemplate { starter: "# Title\n## Choice\n## Options".into(), ..outline() },
        CreateTemplate { starter: "# Title\n## Options\n```\n## Choice\n```".into(), ..outline() },
    ] {
        docs::create_template(root, input).unwrap_err();
    }
    assert_eq!(docs::templates(root, None)?, before);
    Ok(())
}

const HEADER: &str =
    "# Text positions\n\n## Entities\n\n| Entity | Definition | Parts |\n| --- | --- | --- |\n";
const LINE: &str = "|`Line`|One source line number.|—|";
const LINES: &str = "| `Lines` | An inclusive range of source lines. | `Line` |";

fn concepts(body: &str) -> Result<Input> {
    Ok(serde_json::from_value(json!({"id":"positions","template":"concepts","body":body}))?)
}

#[test]
fn reseeding_reviews_old_documents_without_replacing_custom_templates_or_text() -> Result<()> {
    let concepts = json!({
        "id":"concepts", "max_chars":100_000, "min_files":0, "max_files":100, "package_allowed":true,
        "description":"Responsibilities, composition, dependency order and design decisions.",
        "sections":["1. The concepts","2. How the smaller make the larger","3. The order",
                    "4. Main flows","5. Where cases differ","Decided"],
        "starter":"# Concepts\n\n## 1. The concepts\n\n## 2. How the smaller make the larger\n\n## 3. The order\n\n## 4. Main flows\n\n## 5. Where cases differ\n\n## Decided\n"
    });
    check_upgrade(&concepts, "positions", "Entities")?;
    let mut goal = json!({
        "id":"goal", "max_chars":100_000, "min_files":0, "max_files":100, "package_allowed":true,
        "description":"The project's purpose and boundaries.",
        "starter":"# Goal\n\n## Principles\n\n## Not doing\n",
        "sections":["Principles","Not doing"]
    });
    check_upgrade(&goal, "goal", "Business case")?;
    goal.as_object_mut().context("goal outline")?.remove("package_allowed");
    goal["folder_allowed"] = json!(true);
    check_upgrade(&goal, "goal", "Business case")?;
    goal["shape"] = json!("sections");
    goal["rules"] = json!([
        "Name the user and the problem the project solves.",
        "Keep principles that settle tradeoffs and state which requests are out of scope."
    ]);
    check_upgrade(&goal, "goal", "Business case")
}

fn check_customizations(root: &Path, template: &str, old: &Value) -> Result<()> {
    let db = Connection::open(root.join("stopslop/stopslop.db"))?;
    let replace = "UPDATE docs_templates SET content = ?1 WHERE id = ?2";
    let query = "SELECT content FROM docs_templates WHERE id = ?1";
    for (field, value) in [
        ("max_chars", json!(4000)),
        ("rules", json!(["Require owner approval."])),
        ("shape", json!("entities")),
        ("example", json!("Our example.")),
    ] {
        let mut custom = old.clone();
        custom[field] = value;
        let content = custom.to_string();
        db.execute(replace, [&content, template])?;
        assert!(seed(root)?.is_empty());
        let stored: String = db.query_row(query, [template], |row| row.get(0))?;
        assert_eq!(stored, content, "{template}.{field}");
        assert_eq!(docs::templates(root, Some(template))?[field], custom[field]);
    }
    db.execute(replace, [&old.to_string(), template])?;
    Ok(())
}

fn check_upgrade(old: &Value, id: &str, required: &str) -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    seed(root)?;
    let template = old["id"].as_str().context("template id")?;
    let fresh = docs::templates(root, Some(template))?;
    check_customizations(root, template, old)?;
    let starter = old["starter"].as_str().context("starter")?;
    let essay = (starter.replace("\n\n", "\nCafé  \n\n") + "Text\n").replace('\n', "\r\n");
    let mut doc = json!({"id":id, "template":template, "body":essay});
    let before = serde_json::to_value(docs::save(root, serde_json::from_value(doc.clone())?)?)?;
    assert_eq!(before["stale"], false);
    assert!(seed(root)?.is_empty());
    assert_eq!(docs::templates(root, Some(template))?, fresh);
    let current = docs::read(root, Some(id), None, None, None)?;
    assert_eq!(current["body"], essay);
    assert_eq!(current["stale"], true);
    assert_eq!(current["changed"], json!([]));
    assert!(current["template_violation"].as_str().is_some_and(|s| s.contains(required)));
    assert_eq!(docs::stale(root)?.len(), 1);
    assert_eq!(docs::read(root, None, None, Some(false), None)?["documents"], json!([]));
    assert_eq!(docs::read(root, None, None, Some(true), None)?["documents"][0]["id"], id);
    assert_eq!(current["revision"], before["revision"]);
    doc["body"].clone_from(&fresh["example"]);
    doc["revision"].clone_from(&current["revision"]);
    docs::save(root, serde_json::from_value(doc)?)?;
    assert!(seed(root)?.is_empty());
    assert!(docs::stale(root)?.is_empty());
    Ok(())
}

#[test]
fn templates_supply_authoring_rules_and_a_checked_concepts_example() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    seed(root)?;
    let catalog = docs::templates(root, None)?;
    for template in catalog["templates"].as_array().context("missing templates")? {
        assert!(template["rules"].as_array().is_some_and(|rules| !rules.is_empty()));
        if template["id"] == "concepts" {
            assert_eq!(template["shape"], "entities");
            assert_eq!(template["sections"], json!(["Entities"]));
            let starter = template["starter"].as_str().context("missing starter")?;
            docs::save(root, concepts(starter)?).unwrap_err();
            let example = template["example"].as_str().context("missing example")?;
            docs::save(root, concepts(example)?)?;
        } else {
            assert_eq!(template["shape"], "sections");
        }
    }
    Ok(())
}

#[test]
fn concepts_require_an_ordered_table_of_distinct_entities_and_existing_parts() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    seed(root)?;
    for bad in [
        String::new(),
        "File processing begins at the root.".into(),
        "| `X` | | — |".into(),
        "| `X` | Term | |".into(),
        "| `X` | Term | - |".into(),
        "| `X` | Term | `X` |".into(),
        "| File | Term | — |".into(),
        "| ` ` | Term | — |".into(),
        "| `**` | Term | — |".into(),
        "| `Foo Bar` | Term | — |".into(),
        "| `Foo,Bar` | Term | — |".into(),
        "| `X` | Term | — | More |".into(),
        format!("    {LINE}"),
        format!("\t{LINE}"),
        format!("{LINE}\n{LINE}"),
        format!("{LINES}\n{LINE}"),
        format!("{LINE}\n{LINES}\n## Decisions\nDetails."),
        format!("{LINE}\n\n{LINES}"),
        format!("{LINE}\n| `Lines` | Range | `Line`, `Line` |"),
        format!("{LINE}\n| `Lines` | Range | `Line`, `Span` |"),
    ] {
        let err = docs::save(root, concepts(&format!("{HEADER}{bad}"))?).unwrap_err();
        let failure = error::Error::from(err);
        assert_eq!(failure.kind, error::Kind::InvalidArgument, "{bad}");
        assert_eq!(serde_json::to_value(failure)?["details"]["fields"][0]["field"], "body");
    }
    let valid = format!("{HEADER}{LINE}\n{LINES}\n");
    for bad in [
        format!("```\n{valid}```"),
        valid.replace("# Text positions", "# "),
        valid.replace("## Entities", "    ## Entities"),
        valid.replace("## Entities", "## Entities\nA paragraph."),
        valid.replace("Definition", "Implementation"),
        valid.replace("| --- |", "\n| --- |"),
    ] {
        docs::save(root, concepts(&bad)?).unwrap_err();
    }
    assert_eq!(docs::read(root, None, None, None, None)?["documents"], json!([]));
    let body = format!("\n{valid}| `text::位置` | Text position. | `Line`, `Lines` |\n\n");
    let saved = docs::save(root, concepts(&body.replace('\n', "\r\n"))?)?;
    assert!(!saved.summary.stale);
    Ok(())
}

// An authored document that predates workflow links, with both a colliding slug and template.
const LEGACY_REVISION: &str = "0590fa2486596a6ddfb8881d80e84a016c7b4cb33e00289842447a2fb820967d";
const DECISION: &str = "# Decision\n## Options\nA or B\n## Choice\nA";

fn legacy_catalog(root: &Path) -> Result<Connection> {
    fs::create_dir_all(root.join("stopslop"))?;
    let db = Connection::open(root.join("stopslop/stopslop.db"))?;
    db.execute_batch(store::Schema::Templates.sql()?)?;
    docs::create_template(root, CreateTemplate { id: "workflow".into(), ..outline() })?;
    db.execute_batch(
        "CREATE TABLE docs_documents (
            id TEXT PRIMARY KEY, template TEXT NOT NULL, body TEXT NOT NULL,
            hashes TEXT NOT NULL, generation INTEGER NOT NULL
         ) STRICT;",
    )?;
    db.execute(
        "INSERT INTO docs_documents VALUES ('workflows/7', 'workflow', ?1, '{}', 3)",
        [DECISION],
    )?;
    Ok(db)
}

#[test]
fn legacy_reads_and_refusals_do_not_upgrade_or_claim_authored_documents() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    let mut db = legacy_catalog(root)?;
    let id = docs::workflow_document(7);
    let read = || docs::read(root, Some(&id), None, None, None);
    let before = read()?;
    assert_eq!(before["revision"], LEGACY_REVISION);
    assert_eq!(before["stale"], false);
    assert_eq!(docs::for_workflow(root, 7)?["documents"], json!([]));
    let input = |link: Option<i64>| -> Result<Input> {
        Ok(serde_json::from_value(json!({
            "id":id, "template":"workflow", "body":DECISION,
            "revision":LEGACY_REVISION, "workflow_id":link
        }))?)
    };
    docs::save(root, input(Some(7))?).unwrap_err();
    let linked = "SELECT 1 FROM pragma_foreign_key_list('docs_documents')
                  WHERE \"from\"='workflow_id' AND \"table\"='workflow_run' AND on_delete='SET NULL'";
    assert!(!db.prepare(linked)?.exists([])?);
    db.execute_batch(store::Schema::Runs.sql()?)?;
    let tx = db.transaction()?;
    tx.execute("INSERT INTO workflow_run VALUES (7, '{}')", [])?;
    let failure = docs::record_workflow(&tx, 7, "# New run").unwrap_err();
    assert_eq!(error::Error::from(failure).kind, error::Kind::AlreadyExists);
    tx.rollback()?;
    assert!(!db.prepare("SELECT 1 FROM workflow_run")?.exists([])?);
    assert_eq!(read()?, before);
    seed(root)?;
    assert!(db.prepare(linked)?.exists([])?);
    assert_eq!(read()?, before);
    assert_eq!(docs::templates(root, Some("workflow"))?["max_chars"], 64);
    let saved = docs::save(root, input(None)?)?;
    assert_eq!(saved.summary.workflow_id, None);
    docs::append(root, &id, "Confirmed")?;
    assert_ne!(read()?["revision"], LEGACY_REVISION);
    Ok(())
}

#[test]
fn runner_documents_are_atomic_protected_and_independent_of_custom_outlines() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    let mut db = legacy_catalog(root)?;
    db.execute_batch(store::Schema::Runs.sql()?)?;
    let id = docs::workflow_document(8);
    assert_eq!(id, "workflows/8");
    let tx = db.transaction()?;
    docs::record_workflow(&tx, 8, "# Missing").unwrap_err();
    tx.execute("INSERT INTO workflow_run VALUES (8, '{}')", [])?;
    docs::record_workflow(&tx, 8, "# Started")?;
    tx.commit()?;
    let read = || docs::read(root, Some(&id), None, None, None);
    let first = read()?;
    let tx = db.transaction()?;
    docs::record_workflow(&tx, 8, "# Rolled back")?;
    tx.rollback()?;
    assert_eq!(read()?, first);
    let body = format!("# Build\n\n{}", "Evidence 🌎\n".repeat(20_000));
    let tx = db.transaction()?;
    docs::record_workflow(&tx, 8, &body)?;
    tx.commit()?;
    fs::write(root.join("changed"), "new")?;
    seed(root)?;
    let current = read()?;
    assert_ne!(current["revision"], first["revision"]);
    assert_eq!(current["body"], body);
    assert_eq!(current["title"], "Build");
    assert_eq!(current["words"], 40_002);
    assert_eq!(current["workflow_id"], 8);
    assert_eq!(current["template"], "workflow");
    assert_eq!(current["files"], json!([]));
    assert_eq!(current["folders"], json!([]));
    assert_eq!(current["stale"], false);
    assert!(docs::stale(root)?.is_empty());
    let mut summary = current.clone();
    summary.as_object_mut().context("missing document")?.remove("body");
    assert_eq!(docs::for_workflow(root, 8)?["documents"], json!([summary]));
    reject_edits(root, &db, &current)?;
    assert_eq!(read()?, current);
    Ok(())
}

fn reject_edits(root: &Path, db: &Connection, current: &Value) -> Result<()> {
    let append = docs::append(root, "workflows/8.md", "overwrite");
    let error = append.err().context("appended to a run document")?;
    assert_eq!(error::Error::from(error).kind, error::Kind::FailedPrecondition);
    for template in ["workflow", "design-review"] {
        let input = serde_json::from_value(json!({
            "id":"workflows/8.md", "template":template, "body":DECISION,
            "revision":current["revision"]
        }))?;
        let error = docs::save(root, input).err().context("replaced a run document")?;
        assert_eq!(error::Error::from(error).kind, error::Kind::FailedPrecondition);
    }
    // Older clients replace the template without knowing about workflow links.
    let old = "UPDATE docs_documents SET template='note', body='discarded', hashes='{}',
               generation=generation+1 WHERE id='workflows/8'";
    let error = db.execute(old, []).err().context("legacy client replaced a run document")?;
    assert_eq!(error.sqlite_error_code(), Some(rusqlite::ErrorCode::ConstraintViolation));
    Ok(())
}

#[test]
fn concurrent_appends_upgrade_once_and_validate_the_combined_text() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    let db = legacy_catalog(root)?;
    let id = "workflows/7";
    let ready = Barrier::new(2);
    let append = |text| {
        ready.wait();
        docs::append(root, id, text)
    };
    thread::scope(|scope| {
        let first = scope.spawn(|| append("First"));
        append("Second")?;
        first.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic))
    })?;
    let read = || docs::read(root, Some(id), None, None, None);
    let saved = read()?;
    let added = saved["body"].as_str().and_then(|s| s.strip_prefix(DECISION));
    assert!(matches!(added, Some("\nFirst\nSecond" | "\nSecond\nFirst")));
    let generation: i64 =
        db.query_row("SELECT generation FROM docs_documents", [], |r| r.get(0))?;
    assert_eq!(generation, 5);
    docs::append(root, id, "One line too many").unwrap_err();
    assert_eq!(read()?, saved);
    db.execute("UPDATE docs_templates SET content=json_set(content,'$.max_chars',40)", [])?;
    let error = error::Error::from(docs::append(root, id, "x").unwrap_err());
    assert_eq!(error.reason.as_deref(), Some(docs::STALE_DOCUMENT));
    assert_eq!(read()?["revision"], saved["revision"]);
    Ok(())
}
