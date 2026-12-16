//! What is shown of code: signatures, what is about a question, and what is like something.

use std::{
    fs::{create_dir_all, remove_dir_all, write},
    path::{Path, PathBuf},
};

use anyhow::{Context as _, Result};
use git2::Repository;
use graph::{Graph, Outline, Search, Uses, Words};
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

/// A repository of Rust called `name`, with `files`.
fn made(name: &str, files: &[(&str, &str)]) -> Result<(PathBuf, Graph)> {
    let place = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if place.exists() {
        remove_dir_all(&place)?;
    }
    create_dir_all(place.join("src"))?;
    Repository::init(&place)?;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..").canonicalize()?;
    let spec = format!("language \"{}/domain/parsing/languages/rust.toml\"\n", root.display());
    create_dir_all(place.join("arch"))?;
    write(place.join("arch/arch.spec"), spec)?;
    for (path, text) in files {
        write(place.join(path), text)?;
    }
    let graph = Repo::open(&place, &repo::cache()?)?.graph(&Lock::default())?;
    Ok((place, graph))
}

#[test]
fn says_what_is_declared() -> Result<()> {
    let (_, graph) = made("outline", &[("src/lib.rs", CODE)])?;
    let file = graph.file("src/lib.rs").context("it is not read")?;
    assert_eq!(Outline(&graph).outline(file, false).as_deref(), Some(ALL));
    assert_eq!(Outline(&graph).outline(file, true).as_deref(), Some(PUBLIC));
    Ok(())
}

const FILES: [(&str, &str); 2] = [
    (
        "src/kept.rs",
        "/// Fetches what is not here yet, and keeps it.
fn download(url: &str) -> Vec<u8> {
    let answer = get(url);
    write(&answer);
    answer
}

fn size(all: &[Wallet]) -> usize { all.len() }
",
    ),
    (
        "src/other.rs",
        "fn upload(url: &str) -> Vec<u8> {
    let answer = put(url);
    write(&answer);
    answer
}

#[cfg(test)]
mod tests {
    fn downloads() { download(\"a\"); }
}
",
    ),
];

#[test]
fn finds_code_by_its_words() -> Result<()> {
    let (place, graph) = made("words", &FILES)?;
    let words = Words::of(&Search(&graph).texts(&place)?);
    let name =
        |found: Vec<(u32, f64)>| found.first().map(|it| graph.nodes[it.0 as usize].name.clone());
    // By another form of a word, and by the comment above it; not in what is a test.
    assert_eq!(name(words.about("where are downloads kept?")).as_deref(), Some("download"));
    assert_eq!(name(words.about("fetching")).as_deref(), Some("download"));
    assert!(words.about("zebra").is_empty());
    let own = graph.nodes.iter().find(|node| node.name == "download").context("it is not read")?;
    assert_eq!(name(words.like(own.id)).as_deref(), Some("upload"));
    Ok(())
}

const CALLS: &str = "pub struct Kept;

impl Kept {
    pub fn fetch(&self) {}
    fn again(&self) { self.fetch(); }
}

pub struct Shop { kept: Kept }

impl Shop {
    fn open(&self) { self.kept.fetch(); }
    fn shut(&self) { prefetch(); }
}

fn prefetch() {}
";

#[test]
fn says_what_may_use_it() -> Result<()> {
    let (_, graph) = made("maybe", &[("src/lib.rs", CALLS)])?;
    let fetch = graph.nodes.iter().find(|node| node.name == "fetch").context("it is not read")?;
    // What is known is no guess, and what only ends in its name is another.
    let maybe: Vec<(&str, u32)> =
        Uses(&graph).maybe(fetch).into_iter().map(|(from, line)| (&*from.name, line)).collect();
    assert_eq!(maybe, [("open", 11)]);
    let known: Vec<u32> = Uses(&graph).dependents(fetch).iter().map(|it| it.line).collect();
    assert_eq!(known, [5]);
    Ok(())
}
