//! What a spec is locked to is read one way: a lock that cannot be read is told as such, and not as none.

use std::{
    fs::{create_dir_all, remove_dir_all, write},
    path::Path,
};

use anyhow::Result;
use arch::Arch;
use git2::Repository;
use source::Cache;

#[test]
fn an_unreadable_lock_is_named() -> Result<()> {
    let place = Path::new(env!("CARGO_TARGET_TMPDIR")).join("unreadable");
    if place.exists() {
        remove_dir_all(&place)?;
    }
    // A directory where the lock would be is there, and cannot be read.
    create_dir_all(place.join("arch/arch.lock"))?;
    Repository::init(&place)?;
    write(place.join("arch/arch.spec"), "")?;
    let arch = Arch::open(&place, &Cache::own()?)?;
    let said = arch.kept.locked().err().map(|error| format!("{error:#}")).unwrap_or_default();
    assert!(said.starts_with("arch/arch.lock: "), "{said}");
    Ok(())
}
