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
fn replace_module_addresses() -> Result<()> {
    let place = Path::new(env!("CARGO_TARGET_TMPDIR")).join("replaced");
    if place.exists() {
        remove_dir_all(&place)?;
    }
    create_dir_all(place.join(".stopslop"))?;
    Repository::init(&place)?;
    let spec = place.join(".stopslop/stopslop.spec");
    let unchanged = r#"// "https://x/v1/a.wasm"
/- rule "old" "https://x/v1/a.wasm"
architect "https://x/v1/a.wasm"
lookup "https://x/v1/a.wasm" { language "rust.toml" }
"#;
    let original = r##"rule "lookup" /* π */ "https://x/v\u{31}/a.wasm"
language #"rust.toml"#
rule "alias" "https://x/v1/a.wasm"
rule "next" "https://x/v2/a.wasm"
rule "a" "x\\\"y\".wasm"
"##;
    write(&spec, format!("{original}{unchanged}"))?;
    let mut arch = Arch::open(&place, &Cache::locate()?)?;
    arch.replace(&BTreeMap::from([
        ("https://x/v1/a.wasm".to_owned(), "https://x/v2/a.wasm".to_owned()),
        ("https://x/v2/a.wasm".to_owned(), "https://x/v3/a.wasm".to_owned()),
        ("rust.toml".to_owned(), "new/rust.toml".to_owned()),
        ("x\\\"y\".wasm".to_owned(), "z.wasm".to_owned()),
    ]))?;
    let expected = r#"rule "lookup" /* π */ "https://x/v2/a.wasm"
language "new/rust.toml"
rule "alias" "https://x/v2/a.wasm"
rule "next" "https://x/v3/a.wasm"
rule "a" "z.wasm"
"#;
    let replaced = format!("{expected}{unchanged}");
    assert_eq!(read_to_string(&spec)?, replaced);
    assert!(!arch.rewrite(replaced.clone())?);

    write(&spec, "// external edit\n")?;
    let conflict = arch.replace(&BTreeMap::new()).unwrap_err();
    assert_eq!(error::Error::from(conflict).kind, error::Kind::Aborted);
    assert_eq!(arch.text(), replaced);
    assert_eq!(read_to_string(&spec)?, "// external edit\n");
    Ok(())
}
