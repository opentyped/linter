//! What was kept beside the code up to 0.1.3 is moved into `stopslop/`, and what is there already never is.

use std::{
    fs::{create_dir_all, remove_dir_all, write},
    path::{Path, PathBuf},
};

use anyhow::Result;
use git2::Repository;

/// A Git repository of its own at `name`, with nothing in it yet.
fn repository(name: &str) -> Result<PathBuf> {
    let place = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if place.exists() {
        remove_dir_all(&place)?;
    }
    create_dir_all(&place)?;
    Repository::init(&place)?;
    Ok(place)
}

#[test]
fn a_spec_in_arch_stays_where_it_is() -> Result<()> {
    let place = repository("upgraded")?;
    create_dir_all(place.join("stopslop"))?;
    write(place.join("stopslop/stopslop.spec"), "")?;
    assert!(!arch::upgrade(&place.join("stopslop"))?);
    assert!(
        place.join("stopslop/stopslop.spec").is_file() && !place.join("stopslop/stopslop").exists()
    );
    Ok(())
}

#[test]
fn a_repository_called_arch_is_upgraded() -> Result<()> {
    let place = repository("old/arch")?;
    write(place.join("arch.spec"), "")?;
    assert!(arch::upgrade(&place)?);
    assert!(place.join("stopslop/stopslop.spec").is_file() && !place.join("arch.spec").exists());
    Ok(())
}

#[cfg(unix)]
#[test]
fn interrupted_upgrade() -> Result<()> {
    use std::fs;

    let place = repository("interrupted")?;
    let old = place.join("arch");
    let new = place.join("stopslop");
    create_dir_all(&old)?;
    create_dir_all(&new)?;
    let spec = old.join("arch.spec");
    let target = new.join("stopslop.spec");
    let database = old.join("arch.db");
    write(&spec, "layer domain src\n")?;
    drop(store::Store::open(&database)?);
    let original = same_file::Handle::from_path(&database)?;
    let ignore = new.join(".gitignore");
    let rules = b"# keep\r\n/other\r\n/stopslop.db.proposal.1notes.tmp";
    write(&ignore, rules)?;
    write(new.join("stopslop.db.proposal.12.tmp"), "draft")?;

    // All destinations linked, but retirement failed before the first unlink.
    fs::hard_link(&database, new.join("stopslop.db"))?;
    fs::hard_link(&spec, &target)?;
    let extra = place.join("notes");
    fs::hard_link(&spec, &extra)?;
    arch::upgrade(&place).unwrap_err();
    assert!(same_file::is_same_file(&spec, &target)?);
    assert_eq!(fs::read(&ignore)?, rules);
    fs::remove_file(extra)?;

    assert!(arch::upgrade(&place)?);
    assert!(!spec.exists() && !database.exists());
    assert_eq!(arch::existing(&place)?.as_deref(), Some("layer domain src\n"));
    assert_eq!(same_file::Handle::from_path(new.join("stopslop.db"))?, original);
    let git = Repository::open(&place)?;
    assert!(fs::read(&ignore)?.starts_with(rules));
    for name in ["other", "stopslop.db.proposal.12.tmp", "stopslop.db.proposal.1notes.tmp"] {
        assert!(git.status_should_ignore(&Path::new("stopslop").join(name))?);
    }
    assert!(!git.status_should_ignore(Path::new("stopslop/stopslop.db.proposal.12notes.tmp"))?);
    assert!(!arch::upgrade(&place)?);
    Ok(())
}
