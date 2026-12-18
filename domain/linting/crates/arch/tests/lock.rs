//! What a spec is locked to is read one way, and tells three cases apart: there is no lock, the lock is of another
//! text, or it cannot be read. Only the last is an error: who relocks what was locked must not take it for none.

use std::{
    fs::{create_dir_all, remove_dir_all, remove_file, write},
    path::Path,
};

use anyhow::Result;
use arch::{Arch, NoLock};
use download::Cache;
use git2::Repository;
use spec::DigestMap;

#[test]
fn an_unreadable_lock_is_no_missing_one() -> Result<()> {
    let place = Path::new(env!("CARGO_TARGET_TMPDIR")).join("unreadable");
    if place.exists() {
        remove_dir_all(&place)?;
    }
    create_dir_all(place.join("arch"))?;
    Repository::init(&place)?;
    write(place.join("arch/arch.spec"), "")?;
    let arch = Arch::open(&place, &Cache::locate()?)?;
    assert_eq!(arch.locked()?.err(), Some(NoLock::Missing));
    arch.save(&arch.pin(&DigestMap::default())?)?;
    arch.locked()??;
    write(place.join("arch/arch.spec"), "// another\n")?;
    let arch = Arch::open(&place, &Cache::locate()?)?;
    assert_eq!(arch.locked()?.err(), Some(NoLock::Changed));
    // A directory where the lock would be is there, and cannot be read.
    remove_file(place.join("arch/arch.lock"))?;
    create_dir_all(place.join("arch/arch.lock"))?;
    let said = arch.locked().err().map(|error| format!("{error:#}")).unwrap_or_default();
    assert!(said.starts_with("arch/arch.lock: "), "{said}");
    Ok(())
}
