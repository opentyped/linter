//! What is read of a file of a root.

use std::{fs, path::Path};

use anyhow::Result;
use position::{Line, Lines};
use source::Root;

/// Lines are numbered from 1: line 0 is the first, and past the end are those there are.
#[test]
fn lines_are_numbered() -> Result<()> {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("numbered");
    fs::create_dir_all(&root)?;
    fs::write(root.join("pay.rs"), "a\nb\nc\nd\n")?;
    let root = Root { directory: root.clone(), here: root };
    assert_eq!(
        root.lines("pay.rs", Lines { first: Line::from(2), last: Line::from(3) })?.to_string(),
        "2\tb\n3\tc"
    );
    assert_eq!(
        root.lines("pay.rs", Lines { first: Line::from(0), last: Line::from(1) })?.to_string(),
        "1\ta"
    );
    assert_eq!(
        root.lines("pay.rs", Lines { first: Line::from(4), last: Line::from(9) })?.to_string(),
        "4\td"
    );
    Ok(())
}

#[test]
fn edits_reuse_only_active_grammars() -> Result<()> {
    use download::Cache;
    use source::{Builtins, Entry};
    use std::sync::Arc;
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join("grammars");
    fs::create_dir_all(&directory)?;
    let root = Root { here: directory.clone(), directory };
    let cache = Cache::locate()?;
    let mut builtins = Builtins::default();
    let mut read = |files: &[Entry]| builtins.read(files, &root, &cache);
    let files = [Entry::File("fee.py".into()), Entry::File("tax.rs".into())];
    let fee = root.directory.join("fee.py");
    fs::write(&fee, "def fee(): pass")?;
    let first = read(&files[..1])?;
    fs::remove_file(&fee)?;
    assert!(read(&files[..1]).is_err());
    fs::write(fee, "def discount(): pass")?;
    fs::write(root.directory.join("tax.rs"), "fn tax() {}")?;
    let mixed = read(&files)?;
    assert_eq!(mixed.languages.len(), 2);
    assert!(mixed.files[0].unit.declarations.iter().any(|d| d.name == "discount"));
    let python = Arc::downgrade(&first.languages[0]);
    assert!(mixed.languages.iter().any(|lang| Arc::ptr_eq(lang, &first.languages[0])));
    drop((first, mixed));
    assert_eq!(read(&files[1..])?.languages.len(), 1);
    assert!(python.upgrade().is_none());
    Ok(())
}
