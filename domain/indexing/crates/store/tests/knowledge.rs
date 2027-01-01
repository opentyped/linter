//! Search follows versioned files, including changes made outside the running process.
use anyhow::{Context as _, Result};
use rusqlite::Connection;
use serde_json::{Value, json};
use std::{cell::RefCell, fs, path::Path};
use store::{
    Encoder, Store,
    annotations::{self, AnnotationFilter, Availability},
    docs, embedding, local,
    ranking::{self, Query, Ranker, Record},
};

#[derive(Default)]
struct Model(RefCell<Vec<String>>);

impl Encoder for Model {
    fn name(&self) -> &'static str {
        "transport"
    }

    fn vectors(&self, texts: &[String]) -> Vec<Vec<f32>> {
        self.0.borrow_mut().extend_from_slice(texts);
        texts
            .iter()
            .map(|text| {
                let topic = match text.as_str() {
                    "bicycle" | "pedal" => 0,
                    "sailing" | "ship" => 1,
                    "invalid-vector" => return vec![f32::NAN; 256],
                    _ => 2,
                };
                let mut vector = vec![0.0; 256];
                vector[topic] = 1.0;
                vector
            })
            .collect()
    }
}

fn checkout() -> Result<tempfile::TempDir> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    fs::create_dir_all(root.join(".git/objects"))?;
    fs::create_dir_all(root.join(".git/refs/heads"))?;
    fs::write(root.join(".git/HEAD"), "ref: refs/heads/main\n")?;
    fs::write(root.join("lib.rs"), "fn travel() {}\n")?;
    Ok(dir)
}

fn document(root: &Path, id: &str, run: i64, text: &str) -> Result<()> {
    docs::save(
        root,
        docs::Input {
            id: id.into(),
            template: "note".into(),
            body: format!("# Routes\n\n{text}"),
            files: vec!["lib.rs".into()],
            location: None,
            folders: vec![],
            workflow_id: Some(run),
            revision: None,
        },
    )?;
    Ok(())
}

fn note(root: &Path, text: &str) -> Result<annotations::Annotation> {
    let draft = serde_json::from_value(json!({
        "path": "lib.rs", "start_line": 1, "group": "routes", "note": text, "workflow_id": 7,
    }))?;
    annotations::save(root, &draft)
}

fn catalog() -> Vec<Record<()>> {
    vec![Record {
        id: "route".into(),
        title: "Commute".into(),
        body: "bicycle".into(),
        metadata: (),
    }]
}

fn origins(db: &Connection, text: &str) -> Result<Vec<String>> {
    let mut statement = db.prepare(
        "SELECT json_extract(s.value, '$.kind') FROM embedding, json_each(sources) s
         WHERE content = ?1 AND length(vector) = 1024 ORDER BY 1",
    )?;
    Ok(statement.query_map([text], |row| row.get(0))?.collect::<rusqlite::Result<_>>()?)
}

fn source(db: &Connection, text: &str, kind: &str) -> Result<Value> {
    let value: String = db.query_row(
        "SELECT s.value FROM embedding, json_each(sources) s
         WHERE content = ?1 AND json_extract(s.value, '$.kind') = ?2",
        [text, kind],
        |row| row.get(0),
    )?;
    Ok(serde_json::from_str(&value)?)
}

fn knowledge(skill: &str) -> Result<embedding::Knowledge> {
    let mut snapshot = embedding::Knowledge::default();
    let record = Record {
        id: "travel/route".into(),
        title: "Commute".into(),
        body: "bicycle".into(),
        metadata: json!({"kind": "task"}),
    };
    snapshot.definition(
        &record,
        "project",
        Some(".stopslop/tasks/travel/route.yml".into()),
        &json!({"id": "travel/route", "skills": [format!("travel/{skill}")]}),
    )?;
    Ok(snapshot)
}

#[test]
fn filtered_search_keeps_live_origins_and_only_encodes_new_text() -> Result<()> {
    let dir = checkout()?;
    let root = dir.path();
    document(root, "first", 7, "bicycle")?;
    document(root, "second", 8, "hiking")?;
    let saved = note(root, "bicycle")?;
    let model = Model::default();
    let path = root.join(local::LOCAL).join(Store::FILE);
    assert!(!path.exists());
    assert_eq!(knowledge("first")?.refresh(root, Some(&model))?, 6);
    let db = Connection::open(path)?;
    assert_eq!(origins(&db, "bicycle")?, ["annotation", "catalog", "document"]);
    model.0.take();
    let before = source(&db, "bicycle", "catalog")?;
    let offline = Query::new("commute", None)?;
    knowledge("revised")?.search_catalog(root, &offline, |_| Ok(()))?;
    let updated = source(&db, "bicycle", "catalog")?;
    assert_eq!(updated["catalog_kind"], "task");
    assert_eq!(updated["origin"], "project");
    assert_eq!(updated["path"], ".stopslop/tasks/travel/route.yml");
    assert_ne!(before["revision"], updated["revision"]);
    assert_eq!(knowledge("revised")?.refresh(root, Some(&model))?, 0);
    assert_eq!(source(&db, "bicycle", "catalog")?, updated);
    verify_documents(root, &db, &model)?;
    verify_notes(root, &db, &model, saved.content.id)
}

fn verify_documents(root: &Path, db: &Connection, model: &Model) -> Result<()> {
    let ranker = Ranker::new();
    let search = |word, run| {
        let query = Query::new(word, Some(model))?;
        docs::search(root, &ranker, &query, Some(false), Some(run))
    };
    for _ in 0..2 {
        let hits = search("pedal", 7)?;
        assert_eq!(hits["ranking"], "hybrid");
        assert_eq!(hits["matches"][0]["id"], "first");
    }
    assert_eq!(model.0.take(), ["pedal", "pedal"]);

    // A same-length edit to a hidden workflow must be visible to the next query.
    let first = root.join(".stopslop/documents/first.md");
    let body = fs::read_to_string(&first)?;
    fs::write(&first, body.replace("bicycle", "sailing"))?;
    assert_eq!(search("ship", 8)?["matches"], json!([]));
    verify_document_source(root, db, "first", "sailing")?;
    assert_eq!(origins(db, "sailing")?, ["document"]);
    assert_eq!(origins(db, "bicycle")?, ["annotation", "catalog"]);
    assert_eq!(search("ship", 7)?["matches"][0]["excerpt"], "sailing");
    assert_eq!(search("pedal", 7)?["matches"], json!([]));
    assert_eq!(model.0.take(), ["ship", "sailing", "ship", "pedal"]);
    fs::remove_file(first)?;
    search("pedal", 8)?;
    assert_eq!(model.0.take(), ["pedal"]);
    assert!(origins(db, "sailing")?.is_empty());
    assert_eq!(origins(db, "hiking")?, ["document"]);
    verify_document_source(root, db, "second", "hiking")
}

fn verify_document_source(root: &Path, db: &Connection, id: &str, text: &str) -> Result<()> {
    let cached = source(db, text, "document")?;
    let live = docs::read(root, Some(id), None, None, None)?;
    assert_eq!(cached["path"], format!(".stopslop/documents/{id}.md"));
    assert_eq!(cached["revision"], live["revision"]);
    assert_eq!(cached["stale"], live["stale"]);
    Ok(())
}

fn verify_notes(root: &Path, db: &Connection, model: &Model, id: i64) -> Result<()> {
    let ranker = Ranker::new();
    let query = Query::new("pedal", Some(model))?;
    let mut filter = AnnotationFilter { workflow_id: Some(7), ..Default::default() };
    let notes = |f: &AnnotationFilter<'_>| annotations::search(root, &ranker, &query, f);
    assert_eq!(notes(&filter)?["matches"][0]["id"], id);
    fs::remove_file(root.join("lib.rs"))?;
    assert_eq!(notes(&filter)?["matches"], json!([]));
    assert_eq!(origins(db, "bicycle")?, ["annotation", "catalog"]);
    filter.availability = Availability::Unavailable;
    filter.stale = Some(true);
    assert_eq!(notes(&filter)?["matches"][0]["stale"], true);
    let current = annotations::Annotation::read(root, id)?;
    let missing = source(db, "bicycle", "annotation")?;
    assert_eq!(missing["resource"], format!(".stopslop/annotations/{id}.yml"));
    assert_eq!(missing["path"], "lib.rs");
    assert_eq!(missing["start_line"], 1);
    assert_eq!(missing["group"], "routes");
    assert_eq!(missing["stale"], true);
    assert_eq!(missing["revision"], current.revision);
    annotations::delete(root, id, &current.revision)?;
    let query = Query::new("bicycle", None)?;
    annotations::search(root, &ranker, &query, &AnnotationFilter::default())?;
    assert_eq!(origins(db, "bicycle")?, ["catalog"]);
    query.catalog::<(), _>(root, vec![], |_| Ok(()))?;
    assert!(origins(db, "bicycle")?.is_empty());
    assert_eq!(model.0.take(), ["pedal"]);
    Ok(())
}

fn clusters(db: &Connection) -> Result<Value> {
    Ok(serde_json::to_value(embedding::cluster(db, 3)?)?)
}

#[test]
fn search_leaves_unmarked_checkouts_alone_and_protects_project_storage() -> Result<()> {
    let dir = checkout()?;
    let root = dir.path();
    let model = Model::default();
    let query = Query::new("ship", Some(&model))?;
    let ranker = Ranker::new();
    docs::search(root, &ranker, &query, None, None)?;
    annotations::search(root, &ranker, &query, &AnnotationFilter::default())?;
    knowledge("first")?.search_catalog(root, &query, |_| Ok(()))?;
    assert_eq!(knowledge("first")?.refresh(root, Some(&model))?, 0);
    assert!(!root.join(local::PROJECT).exists());

    document(root, "trip", 7, "sailing")?;
    let ignore = root.join(".stopslop/.gitignore");
    fs::write(&ignore, "/scratch/\n/local/\n!/local/")?;
    docs::search(root, &ranker, &query, None, None)?;
    assert!(root.join(local::LOCAL).join(Store::FILE).is_file());
    verify_ignore_rules(root)?;
    store::init(root, None)?;
    verify_ignore_rules(root)?;
    verify_source_edit(root, &query)
}

fn verify_source_edit(root: &Path, query: &Query<'_>) -> Result<()> {
    let ranker = Ranker::new();
    let draft = serde_json::from_value(json!({
        "path": "lib.rs", "scope": "file", "group": "routes", "note": "sailing"
    }))?;
    let saved = annotations::save(root, &draft)?;
    let filter = AnnotationFilter { stale: Some(false), ..Default::default() };
    annotations::search(root, &ranker, query, &filter)?;
    let db = Connection::open(root.join(local::LOCAL).join(Store::FILE))?;
    let first = source(&db, "sailing", "annotation")?;
    assert_eq!(first["source_revision"], json!(saved.source_revision));

    fs::write(root.join("lib.rs"), "fn sail() {}\n")?;
    let hits = annotations::search(root, &ranker, query, &filter)?;
    assert_eq!(hits["matches"], json!([]));
    let live = annotations::Annotation::read(root, saved.content.id)?;
    let edited = source(&db, "sailing", "annotation")?;
    assert_ne!(first["source_revision"], edited["source_revision"]);
    assert_eq!(edited["source_revision"], json!(live.source_revision));
    assert_eq!(edited["revision"], live.revision);
    docs::search(root, &ranker, query, None, Some(8))?;
    verify_document_source(root, &db, "trip", "sailing")
}

fn verify_ignore_rules(root: &Path) -> Result<()> {
    let ignore = root.join(".stopslop/.gitignore");
    assert_eq!(fs::read_to_string(&ignore)?, "/scratch/\n/local/\n!/local/\n/local/\n");
    let git = source::Repository::open(root)?;
    for file in local::DATABASE_FILES {
        assert!(git.ignores(&git.top().join(local::LOCAL).join(file))?);
    }
    assert!(git.ignores(&git.top().join(".stopslop/local/worktrees/id/lib.rs"))?);
    assert!(!git.ignores(&git.top().join(".stopslop/documents/trip.md"))?);
    Ok(())
}

#[test]
fn disposable_index_rebuilds_identical_clusters_from_the_checkout() -> Result<()> {
    let dir = checkout()?;
    let root = dir.path();
    document(root, "trip", 7, "sailing")?;
    let saved = note(root, "bicycle")?;
    let read = || docs::read(root, Some("trip"), None, None, None);
    let before = read()?;
    let model = Model::default();
    let refresh = || ranking::refresh(root, &catalog(), Some(&model));
    let path = root.join(local::LOCAL).join(Store::FILE);
    assert_eq!(refresh()?, 5);
    let db = Connection::open(&path)?;
    let expected = clusters(&db)?;
    assert_eq!(expected.as_array().context("missing groups")?.len(), 3);
    assert_eq!(refresh()?, 0);
    assert_eq!(clusters(&db)?, expected);
    // A change to the pinned model's index version must drop old directions.
    db.pragma_update(None, "user_version", 0)?;
    drop(db);
    assert_eq!(refresh()?, 5);
    assert_eq!(clusters(&Connection::open(&path)?)?, expected);
    fs::remove_dir_all(root.join(local::LOCAL))?;
    assert_eq!(read()?, before);
    let after = annotations::Annotation::read(root, saved.content.id)?;
    assert_eq!(after.revision, saved.revision);
    assert_eq!(ranking::refresh(root, &catalog(), None)?, 0);
    assert!(!root.join(local::LOCAL).exists());
    assert_eq!(refresh()?, 5);
    assert_eq!(clusters(&Connection::open(path)?)?, expected);
    Ok(())
}

#[test]
fn failed_refresh_rolls_back_all_three_kinds_then_retries_changed_notes() -> Result<()> {
    let dir = checkout()?;
    let root = dir.path();
    document(root, "first", 7, "hiking")?;
    let saved = note(root, "bicycle")?;
    let model = Model::default();
    let refresh = |records: &[Record<()>]| ranking::refresh(root, records, Some(&model));
    refresh(&catalog())?;
    let db = Connection::open(root.join(local::LOCAL).join(Store::FILE))?;
    let before = clusters(&db)?;
    let path = root.join(format!(".stopslop/annotations/{}.yml", saved.content.id));
    let original = fs::read_to_string(&path)?;
    fs::remove_file(root.join(".stopslop/documents/first.md"))?;
    fs::write(&path, original.replace("bicycle", "invalid-vector"))?;
    let failure = refresh(&[]).unwrap_err();
    assert!(format!("{failure:#}").contains("finite 256-dimensional search vector"));
    assert_eq!(clusters(&db)?, before);
    fs::write(&path, original.replace("bicycle", "sailing"))?;
    let query = Query::new("ship", Some(&model))?;
    let hidden = AnnotationFilter { workflow_id: Some(8), ..Default::default() };
    let search =
        |filter: &AnnotationFilter<'_>| annotations::search(root, &Ranker::new(), &query, filter);
    assert_eq!(search(&hidden)?["matches"], json!([]));
    assert_eq!(origins(&db, "bicycle")?, ["catalog"]);
    assert_eq!(origins(&db, "sailing")?, ["annotation"]);
    assert_eq!(search(&AnnotationFilter::default())?["matches"][0]["id"], saved.content.id);
    assert_eq!(refresh(&[])?, 0);
    assert!(origins(&db, "hiking")?.is_empty());
    assert!(origins(&db, "bicycle")?.is_empty());
    assert_eq!(origins(&db, "sailing")?, ["annotation"]);
    Ok(())
}
