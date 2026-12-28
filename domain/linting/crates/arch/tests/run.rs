//! Link the native rule engine once. Each sibling file owns one integration suite.
use std::{fs, path::Path};

macro_rules! suites {
    ($($suite:ident),+ $(,)?) => {
        $(mod $suite;)+
        const SUITES: &[&str] = &[$(stringify!($suite)),+];
    };
}

suites!(init, installed, lock, languages, manifests, replace, rules, upgrade);

#[test]
fn every_suite_is_registered() -> std::io::Result<()> {
    for entry in fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests"))? {
        let path = entry?.path();
        if path.is_dir() {
            assert!(
                !path.join("main.rs").is_file(),
                "register a flat test suite for {}",
                path.display()
            );
            continue;
        }
        if path.extension().is_some_and(|ext| ext == "rs") && !path.ends_with("run.rs") {
            let name = path.file_stem().unwrap_or_default().to_string_lossy();
            assert!(SUITES.contains(&name.as_ref()), "add {name} to suites! in tests/run.rs");
        }
    }
    Ok(())
}
