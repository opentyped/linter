//! What was kept is found again, by several at once.

use std::{
    fs::{create_dir_all, read_dir},
    path::Path,
};

use anyhow::Result;
use graph::{DeclarationId, File, FileId, Graph, Kind, Mention, Name, Reference, Target};
use position::{Line, Lines};
use rusqlite::Connection;
use store::{Declaration, Directory, Document, Encoder, Fingerprint, Schema, Snapshot, Store};
use tempfile::TempDir;

/// A vector that says how often a text has the letter `a`, and how often `b`.
struct Letters([char; 2]);

const LETTERS: Letters = Letters(['a', 'b']);

impl Encoder for Letters {
    fn name(&self) -> &'static str {
        "letters"
    }

    fn vectors(&self, texts: &[String]) -> Vec<Vec<f32>> {
        let count = |text: &String, letter: char| {
            f32::from(u8::try_from(text.matches(letter).count()).unwrap_or(u8::MAX))
        };
        texts
            .iter()
            .map(|text| {
                let mut vector = vec![0.0; 256];
                vector[..2].copy_from_slice(&self.0.map(|letter| count(text, letter)));
                vector
            })
            .collect()
    }
}

fn node(id: u32, file: u32, kind: Kind, name: &str) -> graph::Declaration {
    let parent = (kind != Kind::File).then_some(DeclarationId::from(if file == 0 { 0 } else { 2 }));
    let bare = lang::Declaration::bare(kind, name, Lines::one(Line::from(id + 1)));
    let declaration = lang::Declaration { parent, ..bare };
    graph::Declaration::new(declaration, id.into(), FileId::from(file), false)
}

/// `save` in `bank.x` is used by `pay` in `shop.x`.
fn code() -> (Graph, Vec<Document>) {
    let file =
        |path: &str, declarations| File { path: path.to_owned(), declarations, ..File::default() };
    let used = Reference {
        from: 3.into(),
        line: Line::from(7),
        span: None,
        name: Name::new("bank.save"),
        target: Target::Declaration { id: 1.into(), file: FileId::from(0), origins: Vec::new() },
        test: false,
        imported: false,
        called: true,
    };
    let mut graph = Graph::default();
    graph.files = vec![file("bank.x", 0..2), file("shop.x", 2..4)];
    graph.declarations = vec![
        node(0, 0, Kind::File, "bank"),
        node(1, 0, Kind::Function, "save"),
        node(2, 1, Kind::File, "shop"),
        node(3, 1, Kind::Function, "pay"),
    ];
    graph.references = vec![used];
    let text = |node: u32, name: &str, text: &str| Document {
        declaration: node.into(),
        title: name.into(),
        text: text.into(),
    };
    let texts = vec![text(1, "bank save", "keeps aaa"), text(3, "shop pay", "takes bbb")];
    (graph, texts)
}

/// The fingerprint `text` tells.
fn fingerprint(text: &str) -> Fingerprint {
    Fingerprint::from(text.to_owned())
}

/// What was read as `fingerprint`, of which nothing is mentioned.
fn snapshot<'a>(
    fingerprint: &'a Fingerprint,
    graph: &'a Graph,
    documents: &'a [Document],
) -> Snapshot<'a> {
    Snapshot { fingerprint, graph, documents, mentions: &[] }
}

fn temporary_store() -> Result<(TempDir, Store)> {
    let directory = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR"))?;
    let store = Store::open(&directory.path().join("a.db"))?;
    Ok((directory, store))
}

fn add_log(place: &Path, note: &str) -> Result<()> {
    let db = Connection::open(place.join("a.db"))?;
    db.execute_batch(Schema::Logs.sql()?)?;
    db.execute(
        "INSERT INTO log (at, level, target, message, fields) VALUES (1, 'info', 'test', ?1, '{}')",
        [note],
    )?;
    Ok(())
}

fn only_log_message(path: &Path) -> Result<String> {
    Ok(Connection::open(path)?.query_one("SELECT message FROM log", [], |row| row.get(0))?)
}

#[test]
fn code_is_found_again() -> Result<()> {
    let (directory, store) = temporary_store()?;
    let place = directory.path();
    let (graph, texts) = code();
    assert!(!store.is_of(&fingerprint("first"))?);
    store.keep(&snapshot(&fingerprint("first"), &graph, &texts), Some(&LETTERS))?;
    assert!(store.is_of(&fingerprint("first"))? && !store.is_of(&fingerprint("second"))?);
    let save = store.declarations().get_named("save")?;
    assert_eq!((save.path.as_str(), save.body), ("bank.x", Lines::one(Line::from(2))));
    for name in ["sa*", "AV", "save"] {
        let found = store.declarations().find_by_name(name, 9)?;
        assert_eq!(found, std::slice::from_ref(&save), "{name}");
    }
    let users: Vec<(String, u32)> = (store.references().find_of(&save)?.into_iter())
        .map(|it| (it.by.name, it.line.into()))
        .collect();
    assert_eq!(users, [("pay".to_owned(), 7)]);
    // Nothing uses `pay`, nor writes its name.
    let unused = store.declarations().find_unused(&Directory::default())?;
    assert_eq!(unused.into_iter().map(|it| it.name).collect::<Vec<_>>(), ["pay"]);
    // A file uses what is used in it.
    let used = store.references().find_by(&store.declarations().get_named("shop.x")?)?;
    assert_eq!(used[0].target, store::reference::Target::Declaration(save));
    // By its words, whatever form they have, and by what it means.
    let names =
        |found: Vec<Declaration>| -> Vec<String> { found.into_iter().map(|it| it.name).collect() };
    assert_eq!(names(store.about("who is keeping what?", None::<&Letters>, 9)?), ["save"]);
    assert_eq!(names(store.about("b", Some(&LETTERS), 1)?), ["pay"]);
    // What was read before is gone, and what was said is not.
    add_log(place, "slow")?;
    store.keep(&snapshot(&fingerprint("second"), &Graph::default(), &[]), Some(&LETTERS))?;
    assert!(
        store.declarations().get_named("save").is_err()
            && store.about("keeping", Some(&LETTERS), 9)?.is_empty()
    );
    assert_eq!(only_log_message(&place.join("a.db"))?, "slow");
    assert_empty_index(place)?;
    // Who closes it last leaves one file.
    drop(Store::open(&place.join("a.db"))?);
    drop(store);
    assert_eq!(read_dir(place)?.count(), 1);
    Ok(())
}

/// The tables may be others in the next version: what somebody said comes along.
#[test]
fn what_was_said_outlives_the_tables() -> Result<()> {
    type Embedding = (Vec<u8>, String, Vec<u8>);
    let (directory, store) = temporary_store()?;
    let place = directory.path();
    let (graph, texts) = code();
    store.keep(&snapshot(&fingerprint("first"), &graph, &texts), Some(&LETTERS))?;
    drop(store);
    let path = place.join("a.db");
    let before = Connection::open(&path)?;
    before.execute_batch(
        "create table note(id integer primary key, mood text, text text, author text, symbol text, path text);
        create index note_at on note(path);
        insert into note values (7, 'bad', 'slow', 'me', 'save', 'bank.x');
        create table stamp(text text not null) strict;
        insert into stamp values ('old');
        create table origin(name text primary key, value text) strict;
        insert into origin values ('remote', 'upstream');
        create table bookmarks(name text);
        insert into bookmarks values ('saved');
        create table docs_documents(
            id text primary key, template text not null, body text not null,
            hashes text not null, generation integer not null
        ) strict;
        insert into docs_documents values ('guide', 'overview', 'reviewed', '{}', 3);
        insert into workflow_run(id, workflow, request, definition, baseline, status, started_at)
            values ('test', 'review', 'request', '{}', 'base', 'running', 1);
        create table architecture_state(path text);
        insert into architecture_state values ('accepted');
        pragma user_version = 1;",
    )?;
    let embeddings = |db: &Connection| -> Result<Vec<Embedding>> {
        let mut query =
            db.prepare("select digest, content, vector from embedding order by digest")?;
        let rows = query.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?;
        Ok(rows.collect::<Result<_, _>>()?)
    };
    let vectors = embeddings(&before)?;
    assert!(!vectors.is_empty());
    drop(before);
    let store = Store::open(&path)?;
    // Unanchored historical data stays intact and is never treated as reviewed code.
    let legacy = Connection::open(&path)?;
    let fields: (String, String, String, String) = legacy.query_row(
        "SELECT path, symbol, author, text FROM note WHERE id = 7",
        [],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
    )?;
    assert_eq!(fields, ("bank.x".into(), "save".into(), "me".into(), "slow".into()));
    drop(legacy);
    // The version changed, so the code must be read again.
    assert!(
        !store.is_of(&fingerprint("first"))? && store.declarations().get_named("save").is_err()
    );
    let after = Connection::open(place.join("a.db"))?;
    let state = "select id, path from workflow_run cross join architecture_state";
    let kept: (String, String) =
        after.query_row(state, [], |row| Ok((row.get(0)?, row.get(1)?)))?;
    assert_eq!(kept, ("test".into(), "accepted".into()));
    assert!(after.table_exists(None, "stamp")?);
    // The pinned model and disposable index now share one version.
    assert!(embeddings(&after)?.is_empty());
    store.keep(&snapshot(&fingerprint("first"), &graph, &texts), Some(&LETTERS))?;
    assert_eq!(embeddings(&after)?, vectors);
    let unrelated = "select value, bookmarks.name, body from origin, bookmarks, docs_documents
                     where origin.name = 'remote' and id = 'guide' and generation = 3";
    let kept: (String, String, String) =
        after.query_row(unrelated, [], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?;
    assert_eq!(kept, ("upstream".into(), "saved".into(), "reviewed".into()));
    Ok(())
}

/// Each question has its answer, of the code as it was kept and of a copy of it.
#[test]
fn what_is_asked_is_answered() -> Result<()> {
    let (directory, store) = temporary_store()?;
    let (mut graph, texts) = code();
    // `bank.x` is of tests, and `save` calls something called `pay` that nobody says the type of.
    graph.files[0].test = true;
    let mentions =
        [Mention { from: 1.into(), line: Line::from(2), name: "pay".to_owned(), called: true }];
    let snapshot = Snapshot {
        fingerprint: &fingerprint("first"),
        graph: &graph,
        documents: &texts,
        mentions: &mentions,
    };
    store.keep(&snapshot, None::<&Letters>)?;
    let declarations = store.declarations();
    let (save, pay) = (declarations.get_named("save")?, declarations.get_named("pay")?);
    let names =
        |found: Vec<Declaration>| -> Vec<String> { found.into_iter().map(|it| it.name).collect() };
    assert_eq!(declarations.count()?, 4);
    assert_eq!(names(declarations.find_in_file("shop.x")?), ["shop", "pay"]);
    assert_eq!(declarations.find_outline("shop.x")?, std::slice::from_ref(&pay));
    // `save` is in a file of tests, and the name of `pay` is written.
    assert!(declarations.find_unused(&Directory::default())?.is_empty());
    let paths = |directory: String| -> Result<Vec<String>> {
        Ok(store
            .files()
            .find_under(&Directory::from(directory))?
            .into_iter()
            .map(|it| it.path)
            .collect())
    };
    assert_eq!(paths(String::new())?, ["bank.x", "shop.x"]);
    assert_eq!(paths("shop.x".to_owned())?, ["shop.x"]);
    // Only the index knows shop.x. Only the filesystem knows a.db.
    assert!(store.files().contains("shop.x")?);
    assert!(!store.files().contains("a.db")?);
    let maybe = store.mentions().find_of(&pay)?;
    assert_eq!(
        maybe.into_iter().map(|it| (it.by, it.line.into())).collect::<Vec<(Declaration, u32)>>(),
        [(save.clone(), 2)]
    );
    let reached = store.dependents().find_of(&save, 3)?;
    assert_eq!(
        reached.into_iter().map(|it| (it.declaration, it.depth)).collect::<Vec<_>>(),
        [(pay, 1)]
    );
    // A file of tests is among its own tests; and who calls by name alone is only among those it may be.
    let dependents = store.dependents();
    assert_eq!(dependents.find_tests(&["bank.x".to_owned()])?, ["bank.x"]);
    assert!(dependents.find_tests(&["shop.x".to_owned()])?.is_empty());
    assert_eq!(dependents.find_tests_mentioning(&["shop.x".to_owned()])?, ["bank.x"]);
    let copy = directory.path().join("b.db");
    store.copy(&copy)?;
    assert_eq!(Store::open(&copy)?.declarations().get_named("save")?, save);
    Ok(())
}

#[test]
fn replacing_declarations_uses_indexed_foreign_keys() -> Result<()> {
    let (directory, _store) = temporary_store()?;
    let on = Connection::open(directory.path().join("a.db"))?;
    on.pragma_update(None, "foreign_keys", true)?;
    let mut plan = on.prepare("explain query plan delete from code_declaration")?;
    for detail in plan.query_map([], |row| row.get::<_, String>(3))? {
        let detail = detail?;
        assert!(
            !detail.starts_with("SCAN code_mention") && !detail.starts_with("SCAN code_reference"),
            "{detail}"
        );
    }
    Ok(())
}

fn rejected_replacement(invalidate: impl FnOnce(&mut Graph, &mut [Document])) -> Result<()> {
    let (directory, store) = temporary_store()?;
    let (mut graph, mut texts) = code();
    let first = fingerprint("first");
    store.keep(&snapshot(&first, &graph, &texts), None::<&Letters>)?;
    let save = store.declarations().get_named("save")?;
    let users = store.references().find_of(&save)?;

    graph.files[0].path = "other.x".into();
    texts[0].text = "changed".into();
    invalidate(&mut graph, &mut texts);
    let second = fingerprint("second");
    assert!(store.keep(&snapshot(&second, &graph, &texts), None::<&Letters>).is_err());

    assert!(store.is_of(&first)? && !store.is_of(&second)?);
    assert_eq!(store.declarations().get_named("save")?, save);
    assert_eq!(store.references().find_of(&save)?, users);
    assert_eq!(store.about("keeping", None::<&Letters>, 9)?, [save]);
    // Search joins postings to declarations, hiding any orphan.
    let on = Connection::open(directory.path().join("a.db"))?;
    let orphan = "select exists(select 1 from code_posting
                 where rowid not in (select id from code_declaration))";
    assert!(!on.query_row(orphan, [], |row| row.get::<_, bool>(0))?);
    Ok(())
}

#[test]
fn rejects_missing_declaration_parent() -> Result<()> {
    rejected_replacement(|graph, _| {
        graph.declarations[1].syntax.parent = Some(99.into());
    })
}

#[test]
fn rejects_missing_reference_declaration() -> Result<()> {
    rejected_replacement(|graph, _| {
        graph.references[0].target =
            Target::Declaration { id: 99.into(), file: FileId::from(0), origins: Vec::new() };
    })
}

#[test]
fn rejects_missing_reference_file() -> Result<()> {
    rejected_replacement(|graph, _| {
        graph.references[0].target =
            Target::Declaration { id: 1.into(), file: FileId::from(99), origins: Vec::new() };
    })
}

#[test]
fn rejects_orphaned_posting_when_digest_has_no_declaration() -> Result<()> {
    rejected_replacement(|_, texts| {
        texts[1].declaration = 99.into();
    })
}

#[test]
fn rejects_cyclic_parent() -> Result<()> {
    rejected_replacement(|graph, _| {
        graph.declarations[1].syntax.parent = Some(1.into());
    })
}

fn assert_empty_index(place: &Path) -> Result<()> {
    let on = Connection::open(place.join("a.db"))?;
    for table in [
        "code_file",
        "code_declaration",
        "code_reference",
        "code_mention",
        "code_posting",
        "embedding",
    ] {
        let query = format!("select count(*) from {table}");
        assert_eq!(on.query_row(&query, [], |row| row.get::<_, i64>(0))?, 0, "{table}");
    }
    assert!(!on.prepare("pragma foreign_key_check")?.exists([])?);
    Ok(())
}

#[test]
fn corrupt_cache_does_not_preempt_a_retry() -> Result<()> {
    let (directory, original) = temporary_store()?;
    let place = directory.path();
    let cache = place.join("cache");
    let local = place.join("local");
    create_dir_all(&cache)?;
    create_dir_all(&local)?;
    let cached = cache.join(Store::FILE);
    std::fs::write(&cached, "not a database")?;
    let failure = Store::open_in(&local, Some(&cache)).map(drop).unwrap_err();
    assert_eq!(error::Error::from(failure).kind, error::Kind::FailedPrecondition);
    assert!(!local.join(Store::FILE).exists());
    std::fs::remove_file(&cached)?;
    add_log(place, "cached")?;
    original.copy(&cached)?;
    Store::open_in(&local, Some(&cache))?;
    assert_eq!(only_log_message(&local.join(Store::FILE))?, "cached");
    Ok(())
}

#[test]
fn foreign_database_survives_index_open() -> Result<()> {
    let (directory, _) = temporary_store()?;
    let place = directory.path();
    create_dir_all(place.join(store::local::LOCAL))?;
    let path = place.join(store::local::LOCAL).join(Store::FILE);
    Connection::open(&path)?.execute_batch(
        "CREATE TABLE note(id INTEGER PRIMARY KEY, text TEXT);
         INSERT INTO note VALUES(1, 'private');
         CREATE TABLE docs_templates(unrelated TEXT);
         CREATE TABLE file(path TEXT);
         PRAGMA user_version = 1;",
    )?;
    let original = std::fs::read(&path)?;
    let attempts = [Store::open(&path).map(drop), store::init(place, None)];
    for attempt in attempts {
        let failure = error::Error::from(attempt.unwrap_err());
        assert_eq!(failure.kind, error::Kind::FailedPrecondition);
    }
    assert_eq!(std::fs::read(&path)?, original);
    Ok(())
}

#[test]
fn failed_cache_import_preserves_project_files_and_can_retry() -> Result<()> {
    let (directory, original) = temporary_store()?;
    let place = directory.path();
    let base = place.join("cache");
    let cache = store::local::cached(place, &base);
    create_dir_all(&cache)?;
    let cached = cache.join(Store::FILE);
    let ignore = place.join(".gitignore");
    std::fs::write(&ignore, "out/")?;
    std::fs::write(&cached, "invalid")?;
    let error = store::init(place, Some(&base)).unwrap_err();
    assert_eq!(error::Error::from(error).kind, error::Kind::FailedPrecondition);
    assert_eq!(std::fs::read(&ignore)?, b"out/");
    assert!(!place.join(store::local::LOCAL).join(Store::FILE).exists());
    std::fs::remove_file(&cached)?;
    add_log(place, "retry")?;
    original.copy(&cached)?;
    let ui = place.join(store::local::PROJECT).join("ui.json");
    std::fs::write(&ui, "{}")?;
    store::init(place, Some(&base))?;
    assert_eq!(std::fs::read(&ui)?, b"{}");
    assert_eq!(only_log_message(&place.join(store::local::LOCAL).join(Store::FILE))?, "retry");
    assert_eq!(std::fs::read(&ignore)?, b"out/");
    Ok(())
}

#[test]
fn copy_never_overwrites_even_an_empty_destination() -> Result<()> {
    let (directory, original) = temporary_store()?;
    let place = directory.path();
    let destination = place.join("existing.db");
    std::fs::write(&destination, [])?;
    let count = read_dir(place)?.count();
    let failure = original.copy(&destination).unwrap_err();
    assert_eq!(error::Error::from(failure).kind, error::Kind::AlreadyExists);
    assert_eq!(std::fs::metadata(destination)?.len(), 0);
    assert_eq!(read_dir(place)?.count(), count);
    Ok(())
}

#[test]
fn embedding_cache_prunes_offline_and_reuses_shared_text() -> Result<()> {
    let (directory, store) = temporary_store()?;
    let place = directory.path();
    let (graph, mut texts) = code();
    store.keep(&snapshot(&fingerprint("first"), &graph, &texts), Some(&LETTERS))?;
    let on = Connection::open(place.join("a.db"))?;
    let count = || on.query_row("select count(*) from embedding", [], |row| row.get::<_, i64>(0));
    assert_eq!(count()?, 2);
    texts[1].text = texts[0].text.clone();
    store.keep(&snapshot(&fingerprint("shared"), &graph, &texts), None::<&Letters>)?;
    assert_eq!(count()?, 1);
    assert_eq!(store.about("a", Some(&LETTERS), 5)?.len(), 2);
    texts[0].text = "changed".into();
    store.keep(&snapshot(&fingerprint("offline"), &graph, &texts), None::<&Letters>)?;
    assert_eq!(count()?, 1);
    store.keep(&snapshot(&fingerprint("restored"), &graph, &texts), Some(&Limited(1)))?;
    assert_eq!(count()?, 2);
    store.keep(&snapshot(&fingerprint("empty"), &Graph::default(), &[]), None::<&Letters>)?;
    assert_empty_index(place)
}

struct Limited(usize);

impl Encoder for Limited {
    fn name(&self) -> &str {
        LETTERS.name()
    }

    fn vectors(&self, texts: &[String]) -> Vec<Vec<f32>> {
        LETTERS.vectors(&texts[..self.0.min(texts.len())])
    }
}

#[test]
fn embedding_failure_rolls_back_pruning_and_fingerprint() -> Result<()> {
    let (_directory, store) = temporary_store()?;
    let (graph, mut texts) = code();
    let first = fingerprint("original");
    store.keep(&snapshot(&first, &graph, &texts), Some(&LETTERS))?;
    let before = store.about("a", Some(&LETTERS), 5)?;
    texts[0].text = "replacement".into();
    let bad = fingerprint("incomplete");
    let replacement = snapshot(&bad, &graph, &texts);
    store.keep(&replacement, Some(&Limited(0))).unwrap_err();
    let failure = store.about("a", Some(&Limited(0)), 5).unwrap_err();
    assert_eq!(failure.to_string(), "unexpected number of search vectors");
    let matches = store.about("keeping", None::<&Letters>, 5)?;
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].name, "save");
    assert!(store.is_of(&first)?);
    assert_eq!(store.about("a", Some(&LETTERS), 5)?, before);
    Ok(())
}

#[test]
fn embedding_rejects_two_texts_for_one_declaration() -> Result<()> {
    rejected_replacement(|_, texts| {
        texts[1].declaration = texts[0].declaration;
    })
}

/// Identical passages share one vector across code, documentation and annotations.
/// Changing one collection must preserve every other origin, even without the model.
#[test]
fn shared_search_and_clusters_follow_live_origins() -> Result<()> {
    use store::{
        embedding::{cluster, rank, reconcile},
        ranking::{Query, Ranker, Record},
    };

    let (directory, store) = temporary_store()?;
    let place = directory.path();
    let (graph, mut texts) = code();
    texts[1].text = texts[0].text.clone();
    store.keep(&snapshot(&fingerprint("shared"), &graph, &texts), Some(&LETTERS))?;
    let db = Connection::open(place.join("a.db"))?;
    let record = |id: &str, body: &str| Record {
        id: id.into(),
        title: id.into(),
        body: body.into(),
        metadata: serde_json::json!({"id": id}),
    };
    let mut docs = [record("aaa", "keeps aaa\n\nkeeps aaa"), record("bbb", "bbb")];
    let notes = [record("aaa", "keeps aaa")];
    assert_eq!(reconcile(&db, "document", &docs, Some(&Limited(3)))?, 3);
    assert_eq!(reconcile(&db, "annotation", &notes, Some(&Limited(0)))?, 0);

    let groups = cluster(&db, 2)?;
    assert_two_directions(&groups);
    let origins = || -> Result<Vec<serde_json::Value>> {
        let sql = "SELECT sources FROM embedding WHERE content = 'keeps aaa'";
        let json: String = db.query_row(sql, [], |row| row.get(0))?;
        Ok(serde_json::from_str(&json)?)
    };
    assert_eq!(origins()?.len(), 5);
    docs.reverse();
    reconcile(&db, "document", &docs, Some(&Limited(0)))?;
    assert_eq!(serde_json::to_value(cluster(&db, 2)?)?, serde_json::to_value(&groups)?);

    // One query vector is enough. A filtered read cannot prune the rest of the cache.
    let model = Limited(1);
    let query = Query::cached("bazaar", Some(&model), &db)?;
    let results = Ranker::new().search(&query, docs.into())?;
    let json = serde_json::to_value(results)?;
    assert_eq!(json["ranking"], "hybrid");
    assert_eq!(json["matches"][0]["id"], "aaa");
    let offline = Query::cached("keeps", None, &db)?;
    let hits = Ranker::new().search(&offline, notes.into())?;
    assert_eq!(serde_json::to_value(hits)?["ranking"], "text");
    let found = rank(&db, &offline, 1)?;
    assert_eq!(found[0].sources.len(), 5);
    assert_eq!(rank(&db, &query, 10)?.len(), 4);
    assert_eq!(origins()?.len(), 5);

    let bad = [record("new", "replacement")];
    reconcile(&db, "document", &bad, Some(&Limited(0))).unwrap_err();
    assert_eq!(serde_json::to_value(cluster(&db, 2)?)?, serde_json::to_value(groups)?);
    reconcile::<()>(&db, "document", &[], None)?;
    assert_eq!(origins()?.len(), 3);
    store.keep(&snapshot(&fingerprint("gone"), &Graph::default(), &[]), None::<&Letters>)?;
    let note = serde_json::json!({"kind": "annotation", "id": "aaa", "section": 1});
    assert_eq!(origins()?, [note]);
    reconcile::<()>(&db, "annotation", &[], None)?;
    assert!(cluster(&db, 2)?.is_empty());
    assert_empty_index(place)
}

fn assert_two_directions(groups: &[store::embedding::Cluster]) {
    assert_eq!(groups.len(), 2);
    for group in groups {
        assert_eq!(group.members.len(), 2);
        assert!(group.members.iter().all(|member| member.similarity > 0.999));
        assert_eq!(group.links.len(), 1);
        assert_eq!(group.links[0].target, 1 - group.id);
        assert!(group.links[0].similarity.abs() < 0.001);
    }
}
