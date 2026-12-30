//! Replacing the code index must preserve tables and rows outside its ownership.

use anyhow::Result;
use error::{Error, Kind};
use graph::{File, Graph};
use rusqlite::Connection;
use store::{Encoder, Fingerprint, Snapshot, Store, local};

struct NeverEncode;

impl Encoder for NeverEncode {
    fn name(&self) -> &'static str {
        "offline"
    }

    fn vectors(&self, _: &[String]) -> Vec<Vec<f32>> {
        Vec::new()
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
    store.keep(&snapshot, None::<&NeverEncode>)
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
    for name in ["code_file", "Code_File"] {
        refuses_clear(
            &format!(
                "DROP TABLE code_file;
                 CREATE TABLE {name}(id INTEGER PRIMARY KEY, path TEXT UNIQUE, language TEXT,
                                     test INTEGER, owner TEXT);
                 INSERT INTO {name} VALUES(7, 'bank.x', NULL, 0, 'me');"
            ),
            "SELECT 1 FROM code_file WHERE id = 7 AND path = 'bank.x' AND owner = 'me'",
        )?;
    }
    Ok(())
}

#[test]
fn a_view_cannot_claim_an_index_table_name() -> Result<()> {
    refuses_clear(
        "DROP TABLE code_fingerprint;
         CREATE VIEW code_fingerprint AS SELECT 'borrowed' AS text;",
        "SELECT 1 FROM code_fingerprint WHERE text = 'borrowed'",
    )
}

#[test]
fn reusing_a_file_id_cannot_redirect_a_bookmark() -> Result<()> {
    // A refresh would put next.x back at ID 0, satisfying the constraint with the wrong file.
    refuses_clear(
        "UPDATE code_file SET path = 'first.x' WHERE id = 0;
         CREATE TABLE bookmark(file_id INTEGER REFERENCES code_file(id));
         INSERT INTO bookmark VALUES(0);",
        "SELECT 1 FROM bookmark JOIN code_file ON file_id = code_file.id WHERE path = 'first.x'",
    )
}

#[test]
fn clearing_fts_cannot_cascade_through_a_shadow_table() -> Result<()> {
    refuses_clear(
        "INSERT INTO code_posting(rowid, words) VALUES(7, 'saved');
         CREATE TABLE bookmark(item INTEGER REFERENCES code_posting_docsize(id) ON DELETE CASCADE);
         INSERT INTO bookmark VALUES(7);",
        "SELECT 1 FROM bookmark JOIN code_posting_docsize ON item = code_posting_docsize.id WHERE item = 7",
    )
}

#[test]
fn foreign_keys_cannot_change_notes_during_refresh_or_upgrade() -> Result<()> {
    for action in ["CASCADE", "SET NULL", "SET DEFAULT"] {
        refuses_clear(
            &format!(
                "INSERT INTO code_file(id, path, test) VALUES(7, 'bank.x', 0);
                 CREATE TABLE note(id INTEGER PRIMARY KEY, text TEXT,
                                   path TEXT REFERENCES code_file(path) ON DELETE {action});
                 INSERT INTO note VALUES(1, 'keep', 'bank.x');"
            ),
            "SELECT 1 FROM note JOIN code_file USING(path)
             WHERE note.id = 1 AND text = 'keep' AND path = 'bank.x' AND code_file.id = 7",
        )?;
    }
    Ok(())
}

#[test]
fn replacing_vectors_cannot_trigger_a_write_to_an_extension() -> Result<()> {
    refuses_clear(
        "CREATE TABLE bookmark(text TEXT);
         INSERT INTO bookmark VALUES ('kept');
         CREATE TRIGGER lost AFTER DELETE ON embedding BEGIN DELETE FROM bookmark; END;",
        "SELECT 1 FROM bookmark WHERE text = 'kept'",
    )
}

#[test]
fn rebuilding_a_partial_index_preserves_workflows_logs_and_unrelated_tables() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join(Store::FILE);
    refresh(&Store::open(&path)?)?;
    let db = Connection::open(&path)?;
    db.execute_batch(
        "CREATE TABLE bookmark(id INTEGER PRIMARY KEY, label TEXT);
         INSERT INTO bookmark VALUES(7, 'saved');
         INSERT INTO workflow_run VALUES('run', 'audit', 'check', '{}', 'base', 'running', 0, NULL);
         INSERT INTO log(at, level, target, fields, run_id) VALUES(1, 'info', 'test', '{}', 'run');
         DROP TABLE code_mention;",
    )?;
    drop(db);
    let store = Store::open(&path)?;
    let db = Connection::open(&path)?;
    assert!(db.table_exists(None, "code_mention")?);
    assert!(!db.prepare("SELECT 1 FROM code_fingerprint")?.exists([])?);
    refresh(&store)?;
    assert!(db.prepare("SELECT 1 FROM code_file WHERE path = 'next.x'")?.exists([])?);
    assert!(db.prepare("SELECT 1 FROM bookmark WHERE id = 7 AND label = 'saved'")?.exists([])?);
    assert!(
        db.prepare(
            "SELECT 1 FROM log JOIN workflow_run ON run_id = workflow_run.id
         WHERE request = 'check' AND target = 'test'"
        )?
        .exists([])?
    );
    Ok(())
}

#[test]
fn log_retention_preserves_project_extensions_during_index_refresh() -> Result<()> {
    use store::logs::{self, Entry};

    let root = tempfile::tempdir()?;
    let directory = local::runtime(root.path())?;
    let path = directory.join(Store::FILE);
    let store = Store::open(&path)?;
    let db = Connection::open(&path)?;
    db.execute_batch(
        "INSERT INTO log(id, at, level, target, fields)
             VALUES (1, 0, 'info', 'cli', '{}'), (5000, 1, 'info', 'ui', '{}');
         CREATE TABLE bookmark(event INTEGER REFERENCES log(id) ON DELETE CASCADE);
         INSERT INTO bookmark VALUES (1);",
    )?;
    let entries = [Entry {
        id: 0,
        at: 2,
        level: "info".into(),
        target: "mcp".into(),
        message: Some("code_search".into()),
        fields: std::collections::BTreeMap::new(),
        run_id: None,
        assignment_id: None,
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
    db.execute_batch("ALTER TABLE log ADD COLUMN private_data TEXT")?;
    failed();
    assert_eq!(logs::list(root.path(), None)?[0].id, 5001);
    Ok(())
}
