//! What a spec is locked to is read one way, and tells three cases apart: there is no lock, the lock is of another
//! text, or it cannot be read. Only the last is an error: who relocks what was locked must not take it for none.

use std::{
    fs::{create_dir_all, remove_dir_all, remove_file, write},
    path::Path,
    sync::Barrier,
    thread,
};

use anyhow::Result;
use arch::{Arch, DATABASE, Linter, NoLock};
use download::Cache;
use git2::Repository;
use rusqlite::Connection;
use spec::{DigestMap, Lock, Spec, Stored as _};

fn repository(name: &str) -> Result<Arch> {
    let place = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if place.exists() {
        remove_dir_all(&place)?;
    }
    create_dir_all(place.join("stopslop"))?;
    Repository::init(&place)?;
    write(place.join("stopslop/stopslop.spec"), "")?;
    Arch::open(&place, &Cache::locate()?)
}

#[test]
fn a_locked_language_uses_the_embedded_bytes_only_for_the_matching_digest() -> Result<()> {
    let mut arch = repository("embedded-language")?;
    let url = "https://127.0.0.1:9/language-python.toml";
    arch.rewrite(format!("language \"{url}\"\n"))?;
    let missing = Linter::last_locked(&arch)?.describe("python").unwrap_err();
    assert_eq!(error::Error::from(missing).kind, error::Kind::FailedPrecondition);

    let python = include_str!("../../../../parsing/languages/python.toml");
    let mut pins = DigestMap::default();
    pins.keep(url, hash::Sha256::of(python.as_bytes()));
    arch.save(&arch.pin(&pins)?)?;
    assert!(Linter::locked(&arch)?.describe("python")?.is_some());

    let custom = python.replacen("name = \"python\"", "name = \"custom\"", 1);
    let mut pins = DigestMap::default();
    pins.keep(url, Cache::locate()?.keep(custom.as_bytes())?);
    arch.save(&arch.pin(&pins)?)?;
    assert!(Linter::locked(&arch)?.describe("custom")?.is_some());
    Ok(())
}

#[test]
fn language_queries_stop_at_the_first_match_or_error() -> Result<()> {
    let mut arch = repository("first-language")?;
    let python = include_str!("../../../../parsing/languages/python.toml");
    write(arch.root.directory.join("python.toml"), python)?;
    arch.rewrite("language \"python.toml\"\nlanguage \"missing.toml\"\n".to_owned())?;
    let linter = Linter::last_locked(&arch)?;
    assert!(linter.describe("python")?.is_some());
    assert!(matches!(linter.file("order.py")?, spec::layer::File::Plain(_)));
    let errors = [linter.describe("go").unwrap_err(), linter.file("order.go").unwrap_err()];
    for failure in errors {
        assert_eq!(error::Error::from(failure).kind, error::Kind::NotFound);
    }
    Ok(())
}

#[test]
fn an_unreadable_lock_is_no_missing_one() -> Result<()> {
    let arch = repository("unreadable")?;
    let place = &arch.root.directory;
    assert_eq!(arch.locked()?.err(), Some(NoLock::Missing));
    arch.save(&arch.pin(&DigestMap::default())?)?;
    arch.locked()??;
    write(place.join("stopslop/stopslop.spec"), "// another\n")?;
    let arch = Arch::open(place, &Cache::locate()?)?;
    assert_eq!(arch.locked()?.err(), Some(NoLock::Changed));
    // A directory where the lock would be is there, and cannot be read.
    remove_file(place.join(DATABASE))?;
    create_dir_all(place.join("stopslop/stopslop.lock"))?;
    let said = arch.locked().err().map(|error| format!("{error:#}")).unwrap_or_default();
    assert!(said.starts_with("stopslop/stopslop.lock: "), "{said}");
    Ok(())
}

#[test]
fn export_rechecks_the_spec_before_replacing_the_lock() -> Result<()> {
    let arch = repository("export-current")?;
    let root = &arch.root.directory;
    let path = root.join(Lock::FILE);
    arch.save(&arch.pin(&DigestMap::default())?)?;
    let approved = arch.locked()??;
    arch::export_lock(root, &approved)?;
    let before = std::fs::read(&path)?;
    write(root.join(Spec::FILE), "// changed during export\n")?;
    let changed = arch::export_lock(root, &approved).unwrap_err();
    assert_eq!(changed.downcast_ref::<NoLock>(), Some(&NoLock::Changed));
    assert_eq!(std::fs::read(path)?, before);
    Ok(())
}

#[test]
fn lock_updates_preserve_unrelated_records_and_files() -> Result<()> {
    let arch = repository("legacy-records")?;
    let place = &arch.root.directory;
    let lock = arch.pin(&DigestMap::default())?;
    let old = "stopslop/stopslop.accepted";
    write(place.join(Lock::FILE), lock.to_string())?;
    write(place.join(old), "unreadable {")?;
    assert_eq!(arch.locked()??, lock);
    assert!(!place.join(DATABASE).exists());

    let db = Connection::open(place.join(DATABASE))?;
    db.execute_batch(
        "CREATE TABLE workflow_run(id INTEGER PRIMARY KEY, content TEXT NOT NULL) STRICT;
         INSERT INTO workflow_run VALUES(7, 'in progress')",
    )?;
    assert_eq!(arch.locked()??, lock);
    db.execute_batch(
        "CREATE TABLE architecture_state(path TEXT PRIMARY KEY NOT NULL, content TEXT NOT NULL) STRICT;
         INSERT INTO architecture_state VALUES('arch/arch.accepted', 'old {')",
    )?;
    db.execute("INSERT INTO architecture_state VALUES(?1, 'current {')", [old])?;
    assert_eq!(arch.locked()??, lock);
    db.execute("INSERT INTO architecture_state VALUES('arch/arch.lock', ?1)", [lock.to_string()])?;
    write(place.join(Lock::FILE), "bad")?;
    assert_eq!(arch.locked()??, lock);
    arch.save(&lock)?;
    db.execute("UPDATE architecture_state SET content = 'bad' WHERE path = 'arch/arch.lock'", [])?;
    assert_eq!(arch.locked()??, lock);
    for (path, content) in [("arch/arch.accepted", "old {"), (old, "current {")] {
        let saved: String = db.query_row(
            "SELECT content FROM architecture_state WHERE path = ?1",
            [path],
            |row| row.get(0),
        )?;
        assert_eq!(saved, content);
    }
    assert_eq!(std::fs::read_to_string(place.join(old))?, "unreadable {");
    let run: String =
        db.query_row("SELECT content FROM workflow_run WHERE id = 7", [], |row| row.get(0))?;
    assert_eq!(run, "in progress");

    // A broken record cannot revive an older authorization.
    write(place.join(Lock::FILE), lock.to_string())?;
    db.execute("UPDATE architecture_state SET content = '???' WHERE path = ?1", [Lock::FILE])?;
    assert_eq!(arch.locked().unwrap_err().to_string(), DATABASE);
    Ok(())
}

#[test]
fn concurrent_first_writes_keep_both_records() -> Result<()> {
    let arch = repository("concurrent-records")?;
    let lock = arch.pin(&DigestMap::default())?;
    let db = Connection::open(arch.root.directory.join(DATABASE))?;
    let start = Barrier::new(2);
    thread::scope(|scope| -> Result<()> {
        let writer = scope.spawn(|| {
            start.wait();
            arch.save(&lock)
        });
        start.wait();
        db.execute_batch(
            "BEGIN IMMEDIATE;
             CREATE TABLE IF NOT EXISTS architecture_state(
                 path TEXT PRIMARY KEY NOT NULL, content TEXT NOT NULL
             ) STRICT;
             INSERT INTO architecture_state VALUES('stopslop/stopslop.accepted', 'historic');
             COMMIT",
        )?;
        writer.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic))
    })?;
    assert_eq!(arch.locked()??, lock);
    let saved: String = db.query_row(
        "SELECT content FROM architecture_state WHERE path = 'stopslop/stopslop.accepted'",
        [],
        |row| row.get(0),
    )?;
    assert_eq!(saved, "historic");
    assert!(!arch.root.directory.join(Lock::FILE).exists());
    Ok(())
}

#[test]
fn a_proposal_pins_in_its_own_directory_without_writing() -> Result<()> {
    let parent = repository("proposed")?;
    let child = parent.root.directory.join("child");
    create_dir_all(&child)?;
    let text = "// proposed\n";
    let arch = Arch::proposed(&child.join("."), &Cache::locate()?, text.to_owned())?;
    assert_eq!(arch.root.directory, child.canonicalize()?);
    assert_eq!(arch.root.here, arch.root.directory);
    assert_eq!(arch.pin(&DigestMap::default())?.spec(), hash::Sha256::of(text.as_bytes()));
    assert!(!child.join("stopslop").exists());
    assert!(!parent.root.directory.join(DATABASE).exists());
    Ok(())
}

#[test]
fn foreign_database_rejects_architecture_reads_and_writes() -> Result<()> {
    let arch = repository("foreign-architecture")?;
    let path = arch.root.directory.join(DATABASE);
    Connection::open(&path)?.execute_batch("CREATE TABLE private(data TEXT)")?;
    let original = std::fs::read(&path)?;
    let lock = arch.pin(&DigestMap::default())?;
    for result in [arch.locked().map(drop), arch.save(&lock)] {
        let failure = error::Error::from(result.unwrap_err());
        assert_eq!(failure.kind, error::Kind::FailedPrecondition);
    }
    assert_eq!(std::fs::read(path)?, original);
    Ok(())
}
