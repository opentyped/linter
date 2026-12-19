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
