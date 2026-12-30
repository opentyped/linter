//! There is a spec once all it names is had, and not before: who was stopped begins again.

use std::{
    fs::{create_dir_all, read_to_string, remove_dir_all, write},
    os::unix::fs::symlink,
    path::{Path, PathBuf},
};

use anyhow::Result;
use arch::{Arch, NoLock, catalog::Catalog};
use download::Cache;
use git2::Repository;
use serde_json::{Value, json};
use spec::{DigestMap, Spec};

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

/// The definition shipped with the release.
fn definition(name: &str) -> std::io::Result<String> {
    let languages = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../parsing/languages");
    read_to_string(languages.join(format!("{name}.toml")))
}

/// Catalog entries at addresses where nobody answers.
fn modules(languages: &[&str], rules: &[&str]) -> Result<Vec<Value>> {
    let url = |name: &str| format!("https://127.0.0.1:9/{name}");
    let rule = |name: &str| json!({ "name": name, "subject": "architecture", "about": "", "example": { "spec": "", "findings": "" }, "url": url(name) });
    let mut entries = Vec::new();
    for &name in languages {
        entries.push(json!({
            "name": name, "subject": "language", "definition": definition(name)?, "url": url(name)
        }));
    }
    entries.extend(rules.iter().copied().map(rule));
    Ok(entries)
}

/// What a new project with one JavaScript file needs.
fn entries() -> Result<Vec<Value>> {
    modules(&["javascript"], &["cycles", "versions"])
}

/// The catalog of a release that was built with all of `entries`: nothing of it is fetched.
fn built(mut entries: Vec<Value>) -> Result<Catalog> {
    for entry in &mut entries {
        entry["sha256"] = json!("0".repeat(64));
    }
    json!({ "version": "v1", "entries": entries }).to_string().parse()
}

/// An unlocked spec and the release entries to add together.
fn batch(name: &str, text: &str) -> Result<(Arch, Catalog)> {
    let place = repository(name)?;
    create_dir_all(place.join(".stopslop"))?;
    write(place.join(Spec::FILE), text)?;
    let catalog = built(modules(&["python", "typescript", "rust", "go"], &["nesting"])?)?;
    Ok((Arch::open(&place, &Cache::locate()?)?, catalog))
}

/// The whole batch can be added and replayed before the first lock.
#[test]
fn adds_unlocked_batch() -> Result<()> {
    let (mut arch, catalog) = batch("unlocked", "")?;
    let names = ["python", "typescript", "rust", "go", "nesting"];
    let path = arch.root.directory.join(Spec::FILE);
    let added = arch.add(&catalog, &names)?;
    assert_eq!(added.len(), names.len());
    let text = read_to_string(&path)?;
    let declarations = catalog.entries.iter().map(|entry| entry.module().to_string());
    assert!(text.lines().eq(declarations), "{text}");
    assert_eq!(arch.text(), text);
    assert_eq!(arch.locked()?.err(), Some(NoLock::Missing));

    assert!(arch.add(&catalog, &names)?.is_empty());
    assert_eq!(arch.locked()?.err(), Some(NoLock::Missing));
    assert_eq!(arch.text(), text);
    assert_eq!(read_to_string(path)?, text);
    Ok(())
}

#[test]
fn adds_one_language_at_a_time_before_locking() -> Result<()> {
    let (mut arch, catalog) = batch("separate", "")?;
    let python = catalog.get("python")?;
    let go = catalog.get("go")?;
    arch.add(&catalog, &["python"])?;
    arch.add(&catalog, &["go"])?;
    assert!(arch.add(&catalog, &["python", "go"])?.is_empty());
    assert_eq!(arch.text(), format!("{}\n{}\n", python.module(), go.module()));
    assert_eq!(arch.locked()?.err(), Some(NoLock::Missing));
    Ok(())
}

#[test]
fn an_existing_pin_takes_precedence_over_the_catalog_name() -> Result<()> {
    let (mut arch, catalog) = batch("locked-alias", "")?;
    let python = catalog.get("python")?;
    arch.add(&catalog, &["python"])?;
    let mut pins = DigestMap::default();
    pins.keep(&python.url, Cache::locate()?.keep(definition("go")?.as_bytes())?);
    arch.save(&arch.pin(&pins)?)?;
    let error = arch.add(&catalog, &["go"]).unwrap_err();
    assert_eq!(error::Error::from(error).kind, error::Kind::AlreadyExists);
    assert_eq!(arch.text(), format!("{}\n", python.module()));
    arch.locked()??;

    // Removing the declaration alone does not remove its pin from the previous lock.
    arch.rewrite(String::new())?;
    let error = arch.add(&catalog, &["python", "go"]).unwrap_err();
    assert_eq!(error::Error::from(error).kind, error::Kind::AlreadyExists);
    assert!(read_to_string(arch.root.directory.join(Spec::FILE))?.is_empty());
    Ok(())
}

/// A local definition of the last language stops the whole batch.
#[test]
fn rejects_duplicate_language() -> Result<()> {
    let original = "language \"local.toml\"\n";
    let (mut arch, catalog) = batch("duplicate", original)?;
    write(arch.root.directory.join("local.toml"), definition("go")?)?;
    let refused = arch.add(&catalog, &["python", "go"]).err().map(|error| error.to_string());
    assert_eq!(refused.as_deref(), Some("stopslop.spec has `go` already"));
    assert_eq!(arch.text(), original);
    assert_eq!(read_to_string(arch.root.directory.join(Spec::FILE))?, original);
    Ok(())
}

#[test]
fn two_new_addresses_cannot_define_the_same_language() -> Result<()> {
    let (mut arch, mut catalog) = batch("two-origins", "")?;
    let mut alias = built(modules(&["python"], &[])?)?.entries.remove(0);
    alias.name = "alias".to_owned();
    alias.url.push_str("-copy");
    catalog.entries.push(alias);
    let result = arch.add(&catalog, &["python", "alias"]);
    assert_eq!(error::Error::from(result.unwrap_err()).kind, error::Kind::AlreadyExists);
    assert!(read_to_string(arch.root.directory.join(Spec::FILE))?.is_empty());
    Ok(())
}

#[test]
fn an_unpinned_existing_language_still_requires_its_lock() -> Result<()> {
    let original = "language \"https://127.0.0.1:9/custom.toml\"\n";
    let (mut arch, catalog) = batch("external", original)?;
    let error = arch.add(&catalog, &["go"]).unwrap_err();
    assert_eq!(error::Error::from(error).kind, error::Kind::FailedPrecondition);
    assert_eq!(read_to_string(arch.root.directory.join(Spec::FILE))?, original);
    Ok(())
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
        assert!(!place.join(".stopslop").exists());
    }
    let none = Arch::open(&place, &cache).err().map(error::Error::from);
    assert_eq!(none.as_ref().and_then(|e| e.reason.as_deref()), Some(arch::MISSING_SPEC));
    // A new project already has its lock and can run its first check.
    let catalog = built(entries)?;
    let arch = Arch::init(&place, &catalog, &cache)?;
    arch.locked()??;
    assert!(arch.text().contains("`stopslop check`"));
    assert!(Arch::open(&place, &cache).is_ok() && Arch::init(&place, &catalog, &cache).is_err());
    Ok(())
}

#[test]
fn a_spec_that_cannot_be_written_leaves_no_lock() -> Result<()> {
    let place = repository("unwritten")?;
    create_dir_all(place.join(".stopslop"))?;
    // Where the spec would be is a link to where nothing can be written.
    symlink(place.join("none/stopslop.spec"), place.join(".stopslop/stopslop.spec"))?;
    assert!(Arch::init(&place, &built(entries()?)?, &Cache::locate()?).is_err());
    assert!(!place.join(".stopslop/local/stopslop.db").exists());
    assert!(!place.join(".stopslop/stopslop.lock").exists());
    Ok(())
}

#[test]
fn a_spec_above_is_named() -> Result<()> {
    let place = repository("below")?;
    create_dir_all(place.join(".stopslop"))?;
    write(place.join(".stopslop/stopslop.spec"), "")?;
    create_dir_all(place.join("app"))?;
    write(place.join("app/main.js"), "export const two = 2;\n")?;
    let refused = Arch::init(&place.join("app"), &built(entries()?)?, &Cache::locate()?);
    let said = refused.err().map(|error| error.to_string()).unwrap_or_default();
    assert!(said.ends_with(&place.canonicalize()?.display().to_string()), "{said}");
    assert!(!place.join("app/arch").exists());
    Ok(())
}

#[test]
fn nested_spec_boundary() -> Result<()> {
    let parent = tempfile::tempdir()?;
    let root = parent.path();
    Repository::init(root)?;
    create_dir_all(root.join(".stopslop"))?;
    write(root.join(Spec::FILE), "// parent\n")?;
    let child = root.join("child");
    let marker = child.join(Spec::FILE);
    create_dir_all(&marker)?;
    let here = root.join("alias");
    create_dir_all(child.join("src"))?;
    symlink(child.join("src"), &here)?;
    let cache = Cache::locate()?;
    let lock = || arch::lock(&Arch::open(&here, &cache)?, arch::PinPolicy::Preserve);

    let failure = lock().unwrap_err();
    assert_eq!(error::Error::from(failure).kind, error::Kind::FailedPrecondition);
    std::fs::remove_dir(&marker)?;
    symlink("missing", &marker)?;
    let failure = lock().unwrap_err();
    assert_eq!(error::Error::from(failure).kind, error::Kind::PermissionDenied);
    assert!(marker.is_symlink());
    for project in [root, &child] {
        assert!(!project.join(".stopslop/local/stopslop.db").try_exists()?);
        assert!(!project.join(".stopslop/stopslop.lock").try_exists()?);
    }

    std::fs::remove_file(&marker)?;
    write(&marker, "// child\n")?;
    lock()?;
    assert!(!child.join(".stopslop/local/stopslop.db").exists());
    Arch::open(&child, &cache)?.locked()??;
    assert!(child.join(".stopslop/stopslop.lock").is_file());
    assert!(!root.join(".stopslop/local/stopslop.db").try_exists()?);
    assert_eq!(read_to_string(root.join(Spec::FILE))?, "// parent\n");
    Ok(())
}
