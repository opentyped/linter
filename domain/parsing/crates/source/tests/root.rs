//! What is read of a file of a root.

use std::{fs, path::Path};

use anyhow::Result;
use lang::Lines;
use source::Root;

/// A range whose last line is before its first holds no line.
#[test]
fn a_range_backwards_holds_nothing() -> Result<()> {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("backwards");
    fs::create_dir_all(&root)?;
    fs::write(root.join("pay.rs"), "a\nb\nc\nd\n")?;
    let root = Root { directory: root.clone(), here: root };
    assert_eq!(root.lines("pay.rs", Lines { first: 2, last: 3 })?.to_string(), "2\tb\n3\tc");
    assert_eq!(root.lines("pay.rs", Lines { first: 4, last: 2 })?.to_string(), "");
    Ok(())
}
