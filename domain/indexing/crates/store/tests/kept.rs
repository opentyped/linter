//! What was kept is found again, by several at once.

use std::{
    fs::{create_dir_all, read_dir, remove_dir_all},
    path::{Path, PathBuf},
};

use anyhow::Result;
use graph::{DeclarationId, File, FileId, Graph, Kind, Mention, Name, Reference, Target};
use position::{Line, Lines};
use rusqlite::Connection;
use store::{Declaration, Directory, Document, Encoder, Fingerprint, Schema, Snapshot, Store};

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
        texts.iter().map(|text| self.0.map(|letter| count(text, letter)).to_vec()).collect()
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

fn store(name: &str) -> Result<(PathBuf, Store)> {
    let place = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if place.exists() {
        remove_dir_all(&place)?;
    }
    create_dir_all(&place)?;
    let store = Store::open(&place.join("a.db"))?;
    Ok((place, store))
}

fn add_annotation(place: &Path, note: &str) -> Result<()> {
    let db = Connection::open(place.join("a.db"))?;
    db.execute_batch(Schema::Runs.sql()?)?;
    db.execute_batch(Schema::Annotations.sql()?)?;
    db.execute(
        "INSERT INTO annotation (path, subject, note, start_line, end_line, digest, generation)
         VALUES ('bank.x', 'review', ?1, 2, 2, ?2, 1)",
        [note, &"0".repeat(64)],
    )?;
    Ok(())
}

fn annotation(path: &Path) -> Result<String> {
    Ok(Connection::open(path)?.query_row("SELECT note FROM annotation", [], |row| row.get(0))?)
}

#[test]
fn code_is_found_again() -> Result<()> {
    let (place, store) = store("code")?;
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
    add_annotation(&place, "slow")?;
    store.keep(&snapshot(&fingerprint("second"), &Graph::default(), &[]), Some(&LETTERS))?;
    assert!(
        store.declarations().get_named("save").is_err()
            && store.about("keeping", Some(&LETTERS), 9)?.is_empty()
    );
    assert_eq!(annotation(&place.join("a.db"))?, "slow");
    assert_empty_index(&place)?;
    // Who closes it last leaves one file.
    drop(Store::open(&place.join("a.db"))?);
    drop(store);
    assert_eq!(read_dir(&place)?.count(), 1);
    Ok(())
}

/// The tables may be others in the next version: what somebody said comes along.
#[test]
fn what_was_said_outlives_the_tables() -> Result<()> {
    type Embedding = (Vec<u8>, String, Vec<u8>);
    let (place, store) = store("outlived")?;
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
        create table workflow_run(id integer primary key);
        insert into workflow_run values (9);
        create table architecture_state(path text);
        insert into architecture_state values ('accepted');
        pragma user_version = 1;",
    )?;
    let embeddings = |db: &Connection| -> Result<Vec<Embedding>> {
        let mut query =
            db.prepare("select digest, model, vector from embedding order by digest")?;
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
    // The code is read again, and a table of the form before is no more.
    assert!(
        !store.is_of(&fingerprint("first"))? && store.declarations().get_named("save").is_err()
    );
    let after = Connection::open(place.join("a.db"))?;
    let state = "select id, path from workflow_run cross join architecture_state";
    assert_eq!(
        after.query_row(state, [], |row| Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?)))?,
        (9, "accepted".into())
    );
    assert!(!after.table_exists(None, "stamp")?);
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
    let (place, store) = store("asked")?;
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
    let copy = place.join("b.db");
    store.copy(&copy)?;
    assert_eq!(Store::open(&copy)?.declarations().get_named("save")?, save);
    Ok(())
}

#[test]
fn replacing_declarations_uses_indexed_foreign_keys() -> Result<()> {
    let (place, _store) = store("foreign_keys")?;
    let on = Connection::open(place.join("a.db"))?;
    on.pragma_update(None, "foreign_keys", true)?;
    let mut plan = on.prepare("explain query plan delete from declaration")?;
    for detail in plan.query_map([], |row| row.get::<_, String>(3))? {
        let detail = detail?;
        assert!(
            !detail.starts_with("SCAN mention") && !detail.starts_with("SCAN reference"),
            "{detail}"
        );
    }
    Ok(())
}

fn rejected_replacement(
    name: &str,
    invalidate: impl FnOnce(&mut Graph, &mut [Document]),
) -> Result<()> {
    let (place, store) = store(name)?;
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
    let on = Connection::open(place.join("a.db"))?;
    let orphan =
        "select exists(select 1 from posting where rowid not in (select id from declaration))";
    assert!(!on.query_row(orphan, [], |row| row.get::<_, bool>(0))?);
    Ok(())
}

#[test]
fn rejects_missing_declaration_parent() -> Result<()> {
    rejected_replacement("missing_parent", |graph, _| {
        graph.declarations[1].syntax.parent = Some(99.into());
    })
}

#[test]
fn rejects_missing_reference_declaration() -> Result<()> {
    rejected_replacement("missing_reference_declaration", |graph, _| {
        graph.references[0].target =
            Target::Declaration { id: 99.into(), file: FileId::from(0), origins: Vec::new() };
    })
}

#[test]
fn rejects_missing_reference_file() -> Result<()> {
    rejected_replacement("missing_reference_file", |graph, _| {
        graph.references[0].target =
            Target::Declaration { id: 1.into(), file: FileId::from(99), origins: Vec::new() };
    })
}

#[test]
fn rejects_orphaned_posting_when_digest_has_no_declaration() -> Result<()> {
    rejected_replacement("missing_digest_declaration", |_, texts| {
        texts[1].declaration = 99.into();
    })
}

#[test]
fn rejects_cyclic_parent() -> Result<()> {
    rejected_replacement("cyclic_parent", |graph, _| {
        graph.declarations[1].syntax.parent = Some(1.into());
    })
}

fn assert_empty_index(place: &Path) -> Result<()> {
    let on = Connection::open(place.join("a.db"))?;
    for table in ["file", "declaration", "reference", "mention", "posting", "embedding"] {
        let query = format!("select count(*) from {table}");
        assert_eq!(on.query_row(&query, [], |row| row.get::<_, i64>(0))?, 0, "{table}");
    }
    assert!(!on.prepare("pragma foreign_key_check")?.exists([])?);
    Ok(())
}

#[test]
fn corrupt_cache_does_not_preempt_a_retry() -> Result<()> {
    let (place, original) = store("retry_cache")?;
    let cache = place.join("cache");
    let local = place.join("local");
    create_dir_all(&cache)?;
    create_dir_all(&local)?;
    let cached = cache.join(Store::FILE);
    std::fs::write(&cached, "not a database")?;
    assert!(Store::open_in(&local, Some(&cache)).is_err());
    assert!(!local.join(Store::FILE).exists());
    std::fs::remove_file(&cached)?;
    add_annotation(&place, "cached")?;
    original.copy(&cached)?;
    Store::open_in(&local, Some(&cache))?;
    assert_eq!(annotation(&local.join(Store::FILE))?, "cached");
    Ok(())
}

#[test]
fn foreign_database_survives_index_and_docs_open() -> Result<()> {
    let (place, _) = store("foreign-storage")?;
    create_dir_all(place.join("stopslop"))?;
    let path = place.join("stopslop").join(Store::FILE);
    Connection::open(&path)?.execute_batch(
        "CREATE TABLE note(id INTEGER PRIMARY KEY, text TEXT);
         INSERT INTO note VALUES(1, 'private');
         CREATE TABLE docs_templates(unrelated TEXT);
         CREATE TABLE file(path TEXT);
         PRAGMA user_version = 1;",
    )?;
    let original = std::fs::read(&path)?;
    let attempts = [
        Store::open(&path).map(drop),
        store::docs::stale(&place).map(drop),
        store::init(&place, None),
    ];
    for attempt in attempts {
        let failure = error::Error::from(attempt.unwrap_err());
        assert_eq!(failure.kind, error::Kind::FailedPrecondition);
    }
    assert_eq!(std::fs::read(&path)?, original);
    Ok(())
}

#[test]
fn failed_import_leaves_project_untouched_and_retry_preserves_annotations() -> Result<()> {
    let (place, original) = store("retry_init")?;
    let base = place.join("cache");
    let cache = store::local::cached(&place, &base);
    create_dir_all(&cache)?;
    let cached = cache.join(Store::FILE);
    let ignore = place.join(".gitignore");
    std::fs::write(&ignore, "out/")?;
    std::fs::write(&cached, "invalid")?;
    let error = store::init(&place, Some(&base)).unwrap_err();
    assert_eq!(error::Error::from(error).kind, error::Kind::FailedPrecondition);
    assert_eq!(std::fs::read(&ignore)?, b"out/");
    assert!(!place.join("stopslop").exists());
    std::fs::remove_file(&cached)?;
    add_annotation(&place, "retry")?;
    original.copy(&cached)?;
    std::fs::create_dir(place.join("stopslop"))?;
    let ui = place.join("stopslop/ui.json");
    std::fs::write(&ui, "{}")?;
    store::init(&place, Some(&base))?;
    assert_eq!(std::fs::read(&ui)?, b"{}");
    assert_eq!(annotation(&place.join("stopslop/stopslop.db"))?, "retry");
    assert_eq!(std::fs::read(&ignore)?, b"out/\n/stopslop/\n");
    Ok(())
}

#[test]
fn copy_never_overwrites_even_an_empty_destination() -> Result<()> {
    let (place, original) = store("copy_collision")?;
    let destination = place.join("existing.db");
    std::fs::write(&destination, [])?;
    let count = read_dir(&place)?.count();
    let failure = original.copy(&destination).unwrap_err();
    assert_eq!(error::Error::from(failure).kind, error::Kind::AlreadyExists);
    assert_eq!(std::fs::metadata(destination)?.len(), 0);
    assert_eq!(read_dir(&place)?.count(), count);
    Ok(())
}

#[test]
fn embedding_cache_prunes_offline_and_reuses_shared_text() -> Result<()> {
    let (place, store) = store("offline-vectors")?;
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
    assert_empty_index(&place)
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
    let (_place, store) = store("incomplete-vectors")?;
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
    rejected_replacement("duplicate-document", |_, texts| {
        texts[1].declaration = texts[0].declaration;
    })
}
