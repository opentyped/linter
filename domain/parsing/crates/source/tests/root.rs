//! What is read of a file of a root.

use std::{fs, path::Path};

use anyhow::Result;
use source::Folder;

/// A range whose last line is before its first holds no line.
#[test]
fn a_range_backwards_holds_nothing() -> Result<()> {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("backwards");
    fs::create_dir_all(&root)?;
    fs::write(root.join("pay.rs"), "a\nb\nc\nd\n")?;
    let folder = Folder { root: root.clone(), directory: root };
    assert_eq!(folder.numbered("pay.rs", (2, 3))?, "2\tb\n3\tc");
    assert_eq!(folder.numbered("pay.rs", (4, 2))?, "");
    Ok(())
}
