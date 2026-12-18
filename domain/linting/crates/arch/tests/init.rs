//! There is a spec once all it names is had, and not before: who was stopped begins again.

use std::{
    fs::{create_dir_all, read_to_string, remove_dir_all, write},
    path::Path,
};

use anyhow::Result;
use arch::{Arch, Catalog};
use git2::Repository;
use serde_json::json;
use source::Cache;

#[test]
fn nothing_is_left_of_a_beginning_that_failed() -> Result<()> {
    let place = Path::new(env!("CARGO_TARGET_TMPDIR")).join("started");
    if place.exists() {
        remove_dir_all(&place)?;
    }
    create_dir_all(&place)?;
    Repository::init(&place)?;
    write(place.join("main.js"), "export const one = 1;\n")?;
    // Nobody answers there.
    let url = |name: &str| format!("https://127.0.0.1:9/{name}");
    let rule = |name: &str| json!({ "name": name, "subject": "architecture", "about": "", "example": { "spec": "", "findings": "" }, "url": url(name) });
    let languages = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../parsing/languages");
    let javascript = read_to_string(languages.join("javascript.toml"))?;
    let entries = [
        json!({ "name": "javascript", "subject": "language", "definition": javascript, "url": url("javascript") }),
        rule("cycles"),
        rule("versions"),
    ];
    let catalog: Catalog = json!({ "version": "v1", "entries": entries }).to_string().parse()?;
    let cache = Cache::own()?;
    for _ in 0..2 {
        let refused = Arch::init(&place, &catalog, &cache).err().map(|error| error.to_string());
        assert!(refused.is_some_and(|error| error.starts_with("downloading")));
        assert!(!place.join("arch").exists());
    }
    let none = Arch::open(&place, &cache).err().map(|error| error.to_string()).unwrap_or_default();
    assert!(none.ends_with("`linter init` writes one"), "{none}");
    // Who begins is told what to do with what is wrong already. What the release was built with is not fetched.
    let built = |entry: &mut serde_json::Value| entry["sha256"] = json!("0".repeat(64));
    let mut entries = entries;
    entries.iter_mut().for_each(built);
    let catalog: Catalog = json!({ "version": "v1", "entries": entries }).to_string().parse()?;
    assert!(Arch::init(&place, &catalog, &cache)?.text().contains("`linter accept`"));
    assert!(Arch::open(&place, &cache).is_ok() && Arch::init(&place, &catalog, &cache).is_err());
    Ok(())
}
