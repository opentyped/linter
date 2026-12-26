//! There is a spec once all it names is had, and not before: who was stopped begins again.

use std::{
    fs::{create_dir_all, read_to_string, remove_dir_all, write},
    os::unix::fs::symlink,
    path::{Path, PathBuf},
};

use anyhow::Result;
use arch::{Arch, catalog::Catalog};
use download::Cache;
use git2::Repository;
use serde_json::{Value, json};

/// A Git repository of its own at `name`, with a file of JavaScript in it.
fn repository(name: &str) -> Result<PathBuf> {
    let place = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if place.exists() {
        remove_dir_all(&place)?;
    }
    create_dir_all(&place)?;
    Repository::init(&place)?;
    write(place.join("main.js"), "export const one = 1;\n")?;
    Ok(place)
}

/// What a catalog of JavaScript, `cycles` and `versions` has, where nobody answers.
fn entries() -> Result<[Value; 3]> {
    let url = |name: &str| format!("https://127.0.0.1:9/{name}");
    let rule = |name: &str| json!({ "name": name, "subject": "architecture", "about": "", "example": { "spec": "", "findings": "" }, "url": url(name) });
    let languages = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../parsing/languages");
    let javascript = read_to_string(languages.join("javascript.toml"))?;
    Ok([
        json!({ "name": "javascript", "subject": "language", "definition": javascript, "url": url("javascript") }),
        rule("cycles"),
        rule("versions"),
    ])
}

/// The catalog of a release that was built with all of `entries`: nothing of it is fetched.
fn built(mut entries: [Value; 3]) -> Result<Catalog> {
    for entry in &mut entries {
        entry["sha256"] = json!("0".repeat(64));
    }
    json!({ "version": "v1", "entries": entries }).to_string().parse()
}

#[test]
fn nothing_is_left_of_a_beginning_that_failed() -> Result<()> {
    let place = repository("started")?;
    let entries = entries()?;
    let catalog: Catalog = json!({ "version": "v1", "entries": entries }).to_string().parse()?;
    let cache = Cache::locate()?;
    for _ in 0..2 {
        let refused = Arch::init(&place, &catalog, &cache).err().map(|error| error.to_string());
        assert!(refused.is_some_and(|error| error.starts_with("downloading")));
        assert!(!place.join("arch").exists());
    }
    let none = Arch::open(&place, &cache).err().map(|error| error.to_string()).unwrap_or_default();
    assert!(none.ends_with("run the start_new or start_existing workflow to create one"), "{none}");
    // Who begins is told what to do with what is wrong already. What the release was built with is not fetched.
    let catalog = built(entries)?;
    assert!(Arch::init(&place, &catalog, &cache)?.text().contains("`linter accept`"));
    assert!(Arch::open(&place, &cache).is_ok() && Arch::init(&place, &catalog, &cache).is_err());
    Ok(())
}

#[test]
fn a_spec_that_cannot_be_written_leaves_no_lock() -> Result<()> {
    let place = repository("unwritten")?;
    create_dir_all(place.join("arch"))?;
    // Where the spec would be is a link to where nothing can be written.
    symlink(place.join("none/arch.spec"), place.join("arch/arch.spec"))?;
    assert!(Arch::init(&place, &built(entries()?)?, &Cache::locate()?).is_err());
    assert!(!place.join("arch/arch.db").exists());
    assert!(!place.join("arch/arch.lock").exists());
    Ok(())
}

#[test]
fn a_spec_above_is_named() -> Result<()> {
    let place = repository("below")?;
    create_dir_all(place.join("arch"))?;
    write(place.join("arch/arch.spec"), "")?;
    create_dir_all(place.join("app"))?;
    write(place.join("app/main.js"), "export const two = 2;\n")?;
    let refused = Arch::init(&place.join("app"), &built(entries()?)?, &Cache::locate()?);
    let said = refused.err().map(|error| error.to_string()).unwrap_or_default();
    assert!(said.ends_with(&place.canonicalize()?.display().to_string()), "{said}");
    assert!(!place.join("app/arch").exists());
    Ok(())
}
