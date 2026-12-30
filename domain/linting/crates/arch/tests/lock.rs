//! What a spec is locked to is read one way, and tells three cases apart: there is no lock, the lock is of another
//! text, or it cannot be read. Only the last is an error: who relocks what was locked must not take it for none.

use std::{
    fs::{create_dir_all, remove_dir_all, remove_file, write},
    path::Path,
};

use anyhow::{Result};
use arch::{Arch, Linter, NoLock, SpecWriter};
use download::Cache;
use git2::Repository;
use spec::{DigestMap, Lock, Spec, Stored as _};

fn repository(name: &str) -> Result<Arch> {
    let place = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if place.exists() {
        remove_dir_all(&place)?;
    }
    create_dir_all(place.join(".stopslop"))?;
    Repository::init(&place)?;
    write(place.join(".stopslop/stopslop.spec"), "")?;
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
    let approved = arch.pin(&pins)?;
    arch.save(&approved)?;
    let incomplete = Lock::new(approved.spec(), DigestMap::default());
    arch.save(&incomplete).unwrap_err();
    assert_eq!(arch.locked()??, approved);
    assert!(Linter::locked(&arch)?.describe("python")?.is_some());

    let custom = python.replacen("name = \"python\"", "name = \"custom\"", 1);
    let mut pins = DigestMap::default();
    pins.keep(url, Cache::locate()?.keep(custom.as_bytes())?);
    arch.save(&arch.pin(&pins)?)?;
    assert!(Linter::locked(&arch)?.describe("custom")?.is_some());
    assert_eq!(arch.locked()??, arch.pin(&pins)?);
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
    write(place.join(".stopslop/stopslop.spec"), "// another\n")?;
    let arch = Arch::open(place, &Cache::locate()?)?;
    assert_eq!(arch.locked()?.err(), Some(NoLock::Changed));
    // A directory where the lock would be is there, and cannot be read.
    remove_file(place.join(Lock::FILE))?;
    create_dir_all(place.join(".stopslop/stopslop.lock"))?;
    let said = arch.locked().err().map(|error| format!("{error:#}")).unwrap_or_default();
    assert!(said.starts_with(".stopslop/stopslop.lock: "), "{said}");
    Ok(())
}

#[test]
fn rechecks_the_spec_before_replacing_the_lock() -> Result<()> {
    let arch = repository("export-current")?;
    let root = &arch.root.directory;
    let path = root.join(Lock::FILE);
    arch.save(&arch.pin(&DigestMap::default())?)?;
    let approved = arch.locked()??;
    let before = std::fs::read(&path)?;
    write(root.join(Spec::FILE), "// changed during export\n")?;
    arch.save(&approved).unwrap_err();
    assert_eq!(std::fs::read(path)?, before);
    Ok(())
}

#[test]
fn refuses_linked_guard() -> Result<()> {
    let mut arch = repository("linked-guard")?;
    let root = arch.root.directory.clone();
    let guard = store::local::runtime(&root)?.join(store::local::APPLY_LOCK);
    let other = root.join("other");
    write(&other, "unrelated")?;
    std::fs::hard_link(&other, &guard)?;
    let failure = arch.rewrite("// edit".into()).unwrap_err();
    assert_eq!(error::Error::from(failure).kind, error::Kind::PermissionDenied);
    let failure = SpecWriter::try_acquire(&root).map(drop).unwrap_err();
    assert_eq!(error::Error::from(failure).kind, error::Kind::PermissionDenied);
    assert_eq!(std::fs::read_to_string(root.join(Spec::FILE))?, "");
    assert_eq!(std::fs::read_to_string(other)?, "unrelated");

    remove_file(guard)?;
    let writer = SpecWriter::try_acquire(&root)?;
    let busy = SpecWriter::try_acquire(&root).map(drop).unwrap_err();
    assert_eq!(error::Error::from(busy).kind, error::Kind::Unavailable);
    drop(writer);
    assert!(arch.rewrite("// edit".into())?);
    Ok(())
}

#[test]
fn restores_spec_and_pins_when_storage_fails() -> Result<()> {
    let mut arch = repository("restore-approval")?;
    let original = "// original\r\n";
    arch.rewrite(original.into())?;
    arch::lock(&arch, arch::PinPolicy::Preserve)?;
    let prior = arch.locked()??;
    let root = &arch.root.directory;
    let draft = root.join(store::local::LOCAL).join("stopslop.lock.tmp");
    write(&draft,"other writer")?;
    let failure = arch::relock(&arch, "// reviewed\n").unwrap_err();
    assert_eq!(error::Error::from(failure).kind, error::Kind::AlreadyExists);
    assert_eq!(std::fs::read_to_string(draft)?, "other writer");
    assert_eq!(std::fs::read_to_string(root.join(Spec::FILE))?, original);
    assert_eq!(Arch::open(root, &Cache::locate()?)?.locked()??, prior);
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
    assert!(!child.join(".stopslop").exists());
    assert!(!parent.root.directory.join(".stopslop/local/stopslop.db").exists());
    Ok(())
}
