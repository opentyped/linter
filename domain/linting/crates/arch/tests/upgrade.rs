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
    assert!(place.join("stopslop/stopslop.spec").is_file() && !place.join("stopslop/stopslop").exists());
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
