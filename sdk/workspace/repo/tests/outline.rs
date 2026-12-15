//! Code in signatures: what is declared, and nothing of what is inside.

use std::{
    fs::{create_dir_all, remove_dir_all, write},
    path::Path,
};

use anyhow::{Context as _, Result};
use git2::Repository;
use repo::{Lock, Repo};

const CODE: &str = "use std::fmt;

pub struct Wallet {
    pub total: u32,
    owner: String,
}

impl Wallet {
    pub fn pay(&mut self, to: &str, amount: u32)
        -> Result<(), fmt::Error> {
        fn local() {}
        local();
        Ok(())
    }

    fn check(&self) {}
}

fn hidden() {}

#[cfg(test)]
mod tests {
    fn never() {}
}
";

const ALL: &str = "src/lib.rs
  3 pub struct Wallet { total: u32, owner: String }
  8 impl Wallet
    9 pub method pay(to: &str, amount: u32): Result<(), fmt::Error>
    16 method check()
  19 function hidden()
";

const PUBLIC: &str = "src/lib.rs
  3 pub struct Wallet { total: u32, owner: String }
  8 impl Wallet
    9 pub method pay(to: &str, amount: u32): Result<(), fmt::Error>
";

#[test]
fn says_what_is_declared() -> Result<()> {
    let place = Path::new(env!("CARGO_TARGET_TMPDIR")).join("outline");
    if place.exists() {
        remove_dir_all(&place)?;
    }
    create_dir_all(place.join("src"))?;
    Repository::init(&place)?;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..").canonicalize()?;
    let spec = format!("language \"{}/modules/languages/rust.toml\"\n", root.display());
    write(place.join("arch.spec"), spec)?;
    write(place.join("src/lib.rs"), CODE)?;
    let graph = Repo::open(&place, &repo::cache()?)?.graph(&Lock::default())?;
    let file = graph.file("src/lib.rs").context("it is not read")?;
    assert_eq!(graph.outline(file, false).as_deref(), Some(ALL));
    assert_eq!(graph.outline(file, true).as_deref(), Some(PUBLIC));
    Ok(())
}
