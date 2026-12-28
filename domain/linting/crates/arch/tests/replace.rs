//! A spec's addresses are changed by who does not write it by hand: what it names is found however it is written.

use std::{
    collections::BTreeMap,
    fs::{create_dir_all, read_to_string, remove_dir_all, write},
    path::Path,
};

use anyhow::Result;
use arch::Arch;
use download::Cache;
use git2::Repository;

#[test]
fn a_module_is_replaced_whatever_its_text() -> Result<()> {
    let place = Path::new(env!("CARGO_TARGET_TMPDIR")).join("replaced");
    if place.exists() {
        remove_dir_all(&place)?;
    }
    create_dir_all(place.join("stopslop"))?;
    Repository::init(&place)?;
    let spec = place.join("stopslop/stopslop.spec");
    write(&spec, "rule \"a\" \"x\\\\\\\"y\\\".wasm\"\na\n")?;
    let mut arch = Arch::open(&place, &Cache::locate()?)?;
    arch.replace(&BTreeMap::from([("x\\\"y\".wasm".to_owned(), "z.wasm".to_owned())]))?;
    assert_eq!(read_to_string(&spec)?, "rule \"a\" \"z.wasm\"\na\n");
    Ok(())
}
