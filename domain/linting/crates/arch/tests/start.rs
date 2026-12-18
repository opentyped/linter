//! There is a spec once all it names is there, and not before: who was stopped begins again.

use std::{
    fs::{create_dir_all, read_to_string, remove_dir_all, write},
    path::Path,
};

use anyhow::Result;
use arch::{Arch, Catalog, DigestMap, start};
use git2::Repository;
use serde_json::json;
use source::Cache;

#[test]
fn nothing_is_left_of_a_start_that_failed() -> Result<()> {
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
        let arch = start(&place, &catalog, &cache)?;
        let refused = arch.current(&DigestMap::default());
        assert!(refused.is_err_and(|error| error.to_string().starts_with("downloading")));
        assert!(!place.join("arch").exists());
    }
    let none = Arch::open(&place, &cache).err().map(|error| error.to_string()).unwrap_or_default();
    assert!(none.ends_with("`linter init` writes one"), "{none}");
    // Who begins is told what to do with what is wrong already.
    assert!(start(&place, &catalog, &cache)?.kept.keep()?.contains("`linter accept`"));
    assert!(Arch::open(&place, &cache).is_ok() && start(&place, &catalog, &cache).is_err());
    Ok(())
}
