//! Replacing the code index must preserve tables and rows outside its ownership.

use anyhow::Result;
use error::{Error, Kind};
use graph::{File, Graph};
use rusqlite::Connection;
use store::{Encoder, Fingerprint, Schema, Snapshot, Store};

struct FixedVector(f32);

impl Encoder for FixedVector {
    fn name(&self) -> &'static str {
        "fixed"
    }

    fn vectors(&self, texts: &[String]) -> Vec<Vec<f32>> {
        vec![vec![self.0]; texts.len()]
    }
}

fn refresh(store: &Store) -> Result<()> {
    let mut graph = Graph::default();
    graph.files.push(File { path: "next.x".into(), ..File::default() });
    let snapshot = Snapshot {
        fingerprint: &Fingerprint::from("next".to_owned()),
        graph: &graph,
        documents: &[],
        mentions: &[],
    };
    store.keep(&snapshot, Some(&FixedVector(1.0)))
}

fn refuses_clear(change: &str, preserved: &str) -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join(Store::FILE);
    let store = Store::open(&path)?;
    refresh(&store)?;
    let other = Connection::open(&path)?;
    other.execute_batch(change)?;
    assert!(other.prepare(preserved)?.exists([])?, "setup: {change}");

    let refused = |stage: &str, result: Result<()>| -> Result<()> {
        let Err(failure) = result else {
            anyhow::bail!("{stage} allowed an unsafe index clear after {change}");
        };
        assert_eq!(Error::from(failure).kind, Kind::FailedPrecondition, "{stage}: {change}");
        assert!(other.prepare(preserved)?.exists([])?, "{stage}: {change}");
        Ok(())
    };
    // The open handle has already refreshed this index successfully.
    refused("refresh", refresh(&store))?;
    drop(store);
    // Opening a current index may succeed until the first write.
    let reopen = || Store::open(&path).and_then(|index| refresh(&index));
    refused("reopen", reopen())?;
    other.pragma_update(None, "user_version", 0)?;
    refused("upgrade", reopen())?;
    assert_eq!(other.pragma_query_value(None, "user_version", |row| row.get::<_, i32>(0))?, 0);
    Ok(())
}

#[test]
fn unrelated_file_table_survives_refresh_and_upgrade() -> Result<()> {
    for name in ["file", "File"] {
        refuses_clear(
            &format!(
                "DROP TABLE file;
                 CREATE TABLE {name}(id INTEGER PRIMARY KEY, path TEXT UNIQUE, language TEXT,
                                     test INTEGER, owner TEXT);
                 INSERT INTO {name} VALUES(7, 'bank.x', NULL, 0, 'me');"
            ),
            "SELECT 1 FROM file WHERE id = 7 AND path = 'bank.x' AND owner = 'me'",
        )?;
    }
    Ok(())
}

#[test]
fn a_view_cannot_claim_an_index_table_name() -> Result<()> {
    refuses_clear(
        "DROP TABLE fingerprint;
         CREATE VIEW fingerprint AS SELECT 'borrowed' AS text;",
        "SELECT 1 FROM fingerprint WHERE text = 'borrowed'",
    )
}

#[test]
fn reusing_a_file_id_cannot_redirect_a_bookmark() -> Result<()> {
    // A refresh would put next.x back at ID 0, satisfying the constraint with the wrong file.
    refuses_clear(
        "UPDATE file SET path = 'first.x' WHERE id = 0;
         CREATE TABLE bookmark(file_id INTEGER REFERENCES file(id));
         INSERT INTO bookmark VALUES(0);",
        "SELECT 1 FROM bookmark JOIN file ON file_id = file.id WHERE path = 'first.x'",
    )
}

#[test]
fn clearing_fts_cannot_cascade_through_a_shadow_table() -> Result<()> {
    refuses_clear(
        "INSERT INTO posting(rowid, words) VALUES(7, 'saved');
         CREATE TABLE bookmark(item INTEGER REFERENCES posting_docsize(id) ON DELETE CASCADE);
         INSERT INTO bookmark VALUES(7);",
        "SELECT 1 FROM bookmark JOIN posting_docsize ON item = posting_docsize.id WHERE item = 7",
    )
}

#[test]
fn foreign_keys_cannot_change_notes_during_refresh_or_upgrade() -> Result<()> {
    for action in ["CASCADE", "SET NULL", "SET DEFAULT"] {
        refuses_clear(
            &format!(
                "INSERT INTO file(id, path, test) VALUES(7, 'bank.x', 0);
                 CREATE TABLE note(id INTEGER PRIMARY KEY, text TEXT,
                                   path TEXT REFERENCES file(path) ON DELETE {action});
                 INSERT INTO note VALUES(1, 'keep', 'bank.x');"
            ),
            "SELECT 1 FROM note JOIN file USING(path)
             WHERE note.id = 1 AND text = 'keep' AND path = 'bank.x' AND file.id = 7",
        )?;
    }
    Ok(())
}

#[test]
fn upgrade_removes_legacy_symbols_but_keeps_populated_legacy_notes() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join(Store::FILE);
    let db = Connection::open(&path)?;
    db.execute_batch(Schema::Index.sql()?)?;
    // Keep the exact historical spelling and whitespace recorded by SQLite.
    db.execute_batch(
        "CREATE TABLE symbol(
    id integer primary key,
    file integer not null references file(id),
    parent integer,
    kind text not null,
    name text not null,
    says text not null,
    first integer not null,
    last integer not null,
    public integer not null,
    test integer not null,
    text blob
) strict;
CREATE TABLE note(
    id integer primary key,
    path text not null,
    symbol text not null,
    author text not null,
    text text not null
) strict;
INSERT INTO file(id, path, test) VALUES(7, 'bank.x', 0);
INSERT INTO symbol VALUES(1, 7, NULL, 'function', 'save', '', 1, 1, 1, 0, NULL);
INSERT INTO note VALUES(3, 'bank.x', 'save', 'me', 'keep');",
    )?;
    // The setup connection can still report cached table metadata after another drops a table.
    drop(db);
    drop(Store::open(&path)?);
    let db = Connection::open(&path)?;
    assert!(!db.table_exists(None, "symbol")?);
    assert!(
        db.prepare(
            "SELECT 1 FROM note WHERE id = 3 AND path = 'bank.x' AND symbol = 'save'
             AND author = 'me' AND text = 'keep'"
        )?
        .exists([])?
    );
    Ok(())
}

#[test]
fn upgrade_leaves_an_unrelated_symbol_table_unchanged() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join(Store::FILE);
    let db = Connection::open(&path)?;
    db.execute_batch(Schema::Index.sql()?)?;
    // Even the stable columns used for project detection can occur in an unrelated table.
    db.execute_batch(
        "CREATE TABLE symbol(id INTEGER PRIMARY KEY, file, parent, kind, name TEXT UNIQUE, first, last);
         INSERT INTO symbol(id, name) VALUES(7, 'saved');
         INSERT INTO fingerprint VALUES('old');",
    )?;
    let definition = |db: &Connection| {
        db.query_row("SELECT sql FROM sqlite_schema WHERE name = 'symbol'", [], |row| {
            row.get::<_, String>(0)
        })
    };
    let before = definition(&db)?;
    drop(db);
    drop(Store::open(&path)?);
    let db = Connection::open(&path)?;
    assert!(!db.prepare("SELECT 1 FROM fingerprint")?.exists([])?);
    assert_eq!(definition(&db)?, before);
    assert!(db.prepare("SELECT 1 FROM symbol WHERE id = 7 AND name = 'saved'")?.exists([])?);
    Ok(())
}

#[test]
fn upgrade_keeps_legacy_embeddings_in_place() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join(Store::FILE);
    let db = Connection::open(&path)?;
    db.execute_batch(Schema::Runs.sql()?)?;
    // The historical d486e7f9 definition. Copying just the named columns loses rowid 7.
    db.execute_batch(
        "CREATE TABLE embedding(
    digest blob primary key,
    model text not null,
    vector blob not null
) strict;
INSERT INTO embedding(rowid, digest, model, vector) VALUES(7, zeroblob(32), 'fixed', X'0000803F');",
    )?;
    drop(db);
    let store = Store::open(&path)?;
    let db = Connection::open(&path)?;
    assert!(
        db.prepare(
            "SELECT 1 FROM embedding WHERE rowid = 7 AND digest = zeroblob(32)
             AND model = 'fixed' AND vector = X'0000803F'"
        )?
        .exists([])?
    );
    refresh(&store)
}

#[test]
fn log_retention_preserves_project_extensions_during_index_refresh() -> Result<()> {
    use store::logs::{self, Entry};

    let root = tempfile::tempdir()?;
    let directory = root.path().join("stopslop");
    std::fs::create_dir(&directory)?;
    let path = directory.join(Store::FILE);
    let store = Store::open(&path)?;
    let db = Connection::open(&path)?;
    db.execute_batch(Schema::Logs.sql()?)?;
    db.execute_batch(
        "INSERT INTO activity_log(id, timestamp_ms, duration_ms, origin, operation)
             VALUES (1, 0, 0, 'cli', 'seed'), (5000, 1, 1, 'ui', 'overview');
         CREATE TABLE bookmark(event INTEGER REFERENCES activity_log(id) ON DELETE CASCADE);
         INSERT INTO bookmark VALUES (1);",
    )?;
    let entries = [Entry {
        id: 0,
        timestamp_ms: 2,
        duration_ms: 3,
        origin: "mcp".into(),
        operation: "code_search".into(),
        workflow_id: None,
        position: None,
        error_kind: None,
    }];
    let append = || logs::append(root.path(), &entries);
    let failed = || assert_eq!(Error::from(append().unwrap_err()).kind, Kind::FailedPrecondition);
    failed();
    refresh(&store)?;
    assert!(db.prepare("SELECT 1 FROM bookmark WHERE event=1")?.exists([])?);
    assert_eq!(logs::list(root.path(), None)?[0].id, 5000);

    db.execute_batch("DROP TABLE bookmark")?;
    #[cfg(unix)]
    {
        let alias = root.path().join("alias");
        std::fs::hard_link(&path, &alias)?;
        assert_eq!(Error::from(append().unwrap_err()).kind, Kind::PermissionDenied);
        std::fs::remove_file(alias)?;
    }
    append()?;
    let page = logs::list(root.path(), None)?;
    assert_eq!(page.iter().map(|row| row.id).collect::<Vec<_>>(), [5001, 5000]);
    db.execute_batch("ALTER TABLE activity_log ADD COLUMN private_data TEXT")?;
    failed();
    assert_eq!(logs::list(root.path(), None)?[0].id, 5001);
    Ok(())
}
