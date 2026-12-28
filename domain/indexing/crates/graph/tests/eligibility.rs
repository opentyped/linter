//! Which methods a typed parameter can call in production and in a test build.

use std::{fs, path::Path};

use anyhow::{Context as _, Result};
use download::Cache;
use graph::{Graph, Kind, Unresolved};
use source::{Builtins, Entry, Root};

fn read(name: &str, files: &[(&str, &str)]) -> Result<Graph> {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join("eligibility").join(name);
    let mut entries = Vec::new();
    for &(path, text) in files {
        let file = directory.join(path);
        fs::create_dir_all(file.parent().context("missing fixture directory")?)?;
        fs::write(file, text)?;
        entries.push(Entry::File(path.to_owned()));
    }
    let root = Root { here: directory.clone(), directory };
    let graph = Graph::from(Builtins::default().read(&entries, &root, &Cache::locate()?)?);
    for &(path, _) in files {
        assert_eq!(graph.file(path).context("missing fixture")?.broken, None, "{path}");
    }
    Ok(graph)
}

/// The selectors linked in this caller and whether each target is test code.
fn calls<'a>(graph: &'a Graph, caller: &str, test: bool) -> Result<Vec<(&'a str, bool)>> {
    let from = graph.declarations.iter().find(|d| d.syntax.name == caller).context("caller")?;
    assert_eq!(from.test, test, "{caller}");
    let mut targets = Vec::new();
    for call in graph.references.iter().filter(|r| r.from == from.id && r.called) {
        assert_eq!(call.test, test, "{caller}");
        let id = call.target.declaration().context("unresolved call")?;
        let method = &graph.declarations[id.index()];
        assert_eq!(method.syntax.kind, Kind::Method);
        let parent = method.syntax.parent.context("missing method parent")?;
        assert!(graph.declarations[parent.index()].syntax.signature.implements.is_empty());
        targets.push((call.name.text.as_str(), method.test));
    }
    Ok(targets)
}

#[test]
fn test_methods_and_impls_are_local_to_test_callers_in_the_same_file() -> Result<()> {
    let code = r"pub struct Wallet;
trait Store { fn save(&self); fn check(&self); fn live(&self); }
impl Store for Wallet { fn save(&self) {} fn check(&self) {} fn live(&self) {} }
#[cfg(test)]
impl Wallet { fn save(&self) {} }
impl Wallet {
    #[cfg(test)]
    fn check(&self) {}
    fn live(&self) {}
}
fn production(p: Wallet) { p.save(); p.check(); p.live(); }
#[cfg(test)]
fn unit(p: &Wallet) { p.save(); p.check(); p.live(); }
";
    let graph = read("inline", &[("lib.rs", code)])?;
    assert_eq!(calls(&graph, "production", false)?, [("p.live", false)]);
    assert_eq!(
        calls(&graph, "unit", true)?,
        [("p.save", true), ("p.check", true), ("p.live", false)]
    );
    let file = graph.file("lib.rs").context("missing library")?;
    let unresolved = Unresolved::from(&graph);
    assert!(unresolved.may_name(file, "save"));
    assert!(unresolved.may_name(file, "check"));
    assert!(!unresolved.may_name(file, "live"));
    Ok(())
}

#[test]
fn production_filters_test_methods_before_deciding_uniqueness() -> Result<()> {
    let code = r"struct Wallet;
#[cfg(not(test))]
impl Wallet { fn save(&self) {} }
#[cfg(test)]
impl Wallet { fn save(&self) {} }
fn production(p: Wallet) { p.save(); }
#[cfg(test)]
fn unit(p: Wallet) { p.save(); }
";
    let graph = read("alternatives", &[("lib.rs", code)])?;
    assert_eq!(calls(&graph, "production", false)?, [("p.save", false)]);
    // The negative condition is not classified. Neither candidate is proven unique here.
    assert!(calls(&graph, "unit", true)?.is_empty());
    let file = graph.file("lib.rs").context("missing library")?;
    assert!(!Unresolved::from(&graph).may_name(file, "save"));
    Ok(())
}

#[test]
fn separate_test_modules_share_methods_that_importers_cannot_see() -> Result<()> {
    let bank = "[package]\nname = 'bank'\nversion = '0.1.0'\nedition = '2024'\n";
    let shop = "[package]\nname = 'shop'\nversion = '0.1.0'\nedition = '2024'\n\
                [dependencies]\nbank = { path = '../bank' }\n";
    let library = r"pub struct Wallet;
impl Wallet { pub fn live(&self) {} }
#[cfg(test)]
mod support;
#[cfg(test)]
mod checks;
";
    let support = "use crate::Wallet; impl Wallet { pub fn save(&self) {} }";
    let checks = "use crate::Wallet; fn internal(p: Wallet) { p.live(); p.save(); }";
    let client = |name: &str, gate: &str| {
        format!(
            "use bank::Wallet;
trait Store {{ fn save(&self); }}
impl Store for Wallet {{ fn save(&self) {{}} }}
{gate}
fn {name}(p: Wallet) {{ p.live(); p.save(); }}
"
        )
    };
    let binary = format!("{}fn main() {{}}", client("binary", "#[cfg(test)]"));
    let graph = read(
        "imports",
        &[
            ("bank/Cargo.toml", bank),
            ("bank/src/lib.rs", library),
            ("bank/src/support.rs", support),
            ("bank/src/checks.rs", checks),
            ("bank/tests/payment.rs", &client("integration", "")),
            ("bank/src/bin/report.rs", &binary),
            ("shop/Cargo.toml", shop),
            ("shop/src/lib.rs", &client("dependent", "#[cfg(test)]")),
        ],
    )?;
    assert_eq!(calls(&graph, "internal", true)?, [("p.live", false), ("p.save", true)]);
    for caller in ["integration", "dependent", "binary"] {
        assert_eq!(calls(&graph, caller, true)?, [("p.live", false)], "{caller}");
    }
    Ok(())
}

#[test]
fn directory_modules_share_exported_test_methods_only_with_their_own_tests() -> Result<()> {
    let wallet = "package bank\ntype Base struct{}\nfunc (Base) Save() {}\n\
                  type Wallet struct{ Base }\nfunc (Wallet) Live() {}\n";
    let client = |package: &str, name: &str| {
        format!(
            "package {package}_test\nimport \"example.com/shop/bank\"\n\
             func {name}(p bank.Wallet) {{ p.Live(); p.Save() }}\n"
        )
    };
    let graph = read(
        "directories",
        &[
            ("go.mod", "module example.com/shop\n\ngo 1.24\n"),
            ("bank/wallet.go", wallet),
            ("bank/export_test.go", "package bank\nfunc (Wallet) Save() {}\n"),
            ("bank/bank_test.go", &client("bank", "local")),
            ("shop.go", "package shop\n"),
            ("shop_test.go", &client("shop", "importer")),
        ],
    )?;
    assert_eq!(calls(&graph, "local", true)?, [("p.Live", false), ("p.Save", true)]);
    assert_eq!(calls(&graph, "importer", true)?, [("p.Live", false)]);
    Ok(())
}
