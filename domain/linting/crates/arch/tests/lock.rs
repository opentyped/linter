//! What a spec is locked to is read one way, and tells three cases apart: there is no lock, the lock is of another
//! text, or it cannot be read. Only the last is an error: who relocks what was locked must not take it for none.

use std::{
    fs::{create_dir_all, remove_dir_all, remove_file, write},
    path::Path,
    sync::Barrier,
    thread,
};

use anyhow::Result;
use arch::{Accepted, Arch, DATABASE, NoLock};
use download::Cache;
use git2::Repository;
use rusqlite::Connection;
use spec::{DigestMap, Lock, Stored as _};

fn repository(name: &str) -> Result<Arch> {
    let place = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if place.exists() {
        remove_dir_all(&place)?;
    }
    create_dir_all(place.join("arch"))?;
    Repository::init(&place)?;
    write(place.join("arch/arch.spec"), "")?;
    Arch::open(&place, &Cache::locate()?)
}

#[test]
fn an_unreadable_lock_is_no_missing_one() -> Result<()> {
    let arch = repository("unreadable")?;
    let place = &arch.root.directory;
    assert_eq!(arch.locked()?.err(), Some(NoLock::Missing));
    arch.save(&arch.pin(&DigestMap::default())?)?;
    arch.locked()??;
    write(place.join("arch/arch.spec"), "// another\n")?;
    let arch = Arch::open(place, &Cache::locate()?)?;
    assert_eq!(arch.locked()?.err(), Some(NoLock::Changed));
    // A directory where the lock would be is there, and cannot be read.
    remove_file(place.join(DATABASE))?;
    create_dir_all(place.join("arch/arch.lock"))?;
    let said = arch.locked().err().map(|error| format!("{error:#}")).unwrap_or_default();
    assert!(said.starts_with("arch/arch.lock: "), "{said}");
    Ok(())
}

#[test]
fn legacy_records_are_superseded_independently() -> Result<()> {
    let arch = repository("legacy-records")?;
    let place = &arch.root.directory;
    let lock = arch.pin(&DigestMap::default())?;
    let old = "problems {\n each \"a.rs\" \"below\"\n each \"a.rs\" \"below\"\n}\n";
    write(place.join(Lock::FILE), lock.to_string())?;
    write(place.join(Accepted::FILE), old)?;
    assert_eq!(arch.locked()??, lock);
    assert_eq!(arch.read::<Accepted>()?, Some(old.parse()?));
    assert!(!place.join(DATABASE).exists());

    let db = Connection::open(place.join(DATABASE))?;
    db.execute_batch(
        "CREATE TABLE workflow_run(id INTEGER PRIMARY KEY, content TEXT NOT NULL) STRICT;
         CREATE TABLE workflow_test(n INTEGER);
         INSERT INTO workflow_test VALUES(7)",
    )?;
    assert_eq!(arch.locked()??, lock);
    arch.save(&lock)?;
    write(place.join(Lock::FILE), "bad")?;
    assert_eq!(arch.locked()??, lock);
    let accepted = arch.read::<Accepted>()?.unwrap_or_default();
    assert_eq!(accepted.problems().len(), 2);
    assert!(
        accepted
            .problems()
            .iter()
            .all(|p| { p.rule == "each" && p.path == "a.rs" && p.message == "below" })
    );
    arch.save(&Accepted::default())?;
    assert_eq!(arch.read::<Accepted>()?, Some(Accepted::default()));
    assert_eq!(std::fs::read_to_string(place.join(Accepted::FILE))?, old);
    assert_eq!(db.query_row("SELECT n FROM workflow_test", [], |row| row.get::<_, i32>(0))?, 7);

    // A broken record cannot revive an older authorization.
    write(place.join(Lock::FILE), lock.to_string())?;
    db.execute("UPDATE architecture_state SET content = '???'", [])?;
    for error in [arch.locked().err(), arch.read::<Accepted>().err()] {
        assert_eq!(error.map(|e| e.to_string()).as_deref(), Some(DATABASE));
    }
    Ok(())
}

#[test]
fn concurrent_first_writes_keep_both_records() -> Result<()> {
    let arch = repository("concurrent-records")?;
    let lock = arch.pin(&DigestMap::default())?;
    let accepted: Accepted = "problems {\n each \"a.rs\" \"below\"\n}\n".parse()?;
    let start = Barrier::new(2);
    thread::scope(|scope| -> Result<()> {
        let writer = scope.spawn(|| {
            start.wait();
            arch.save(&lock)
        });
        start.wait();
        arch.save(&accepted)?;
        writer.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic))
    })?;
    assert_eq!(arch.locked()??, lock);
    assert_eq!(arch.read::<Accepted>()?, Some(accepted));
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
    assert!(!child.join("arch").exists());
    assert!(!parent.root.directory.join(DATABASE).exists());
    Ok(())
}

#[test]
fn foreign_database_rejects_architecture_reads_and_writes() -> Result<()> {
    let arch = repository("foreign-architecture")?;
    let path = arch.root.directory.join(DATABASE);
    Connection::open(&path)?.execute_batch("CREATE TABLE private(data TEXT)")?;
    let original = std::fs::read(&path)?;
    for result in [arch.locked().map(drop), arch.save(&Accepted::default())] {
        let failure = error::Error::from(result.unwrap_err());
        assert_eq!(failure.kind, error::Kind::FailedPrecondition);
    }
    assert_eq!(std::fs::read(path)?, original);
    Ok(())
}
