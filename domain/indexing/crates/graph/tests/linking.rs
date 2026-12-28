//! Public graph results that depend on a file's position and on the package it names.

use std::{fs, path::Path};

use anyhow::{Context as _, Result};
use download::Cache;
use graph::{Graph, Kind, Target, Unresolved};
use source::{Builtins, Entry, Root};

fn read(name: &str, files: &[(&str, &str)]) -> Result<Graph> {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join("linking").join(name);
    let mut entries = Vec::new();
    for &(path, text) in files {
        let file = directory.join(path);
        fs::create_dir_all(file.parent().context("missing fixture directory")?)?;
        fs::write(file, text)?;
        entries.push(Entry::File(path.to_owned()));
    }
    let root = Root { here: directory.clone(), directory };
    Ok(Builtins::default().read(&entries, &root, &Cache::locate()?)?.into())
}

#[test]
fn go_alias_methods_share_the_original_type_and_keep_defined_types_distinct() -> Result<()> {
    let types = "package shop
type Wallet struct{}
type Alias = Wallet
type Chain = Alias
type Ptr = *Wallet
type Defined Wallet
func (Wallet) Normal() {}
func (Alias) Save() {}
func (Defined) Other() {}
";
    let calls = "package shop
func pay(w Wallet, a Alias, c Chain, p Ptr, d Defined) {
    w.Normal(); w.Save()
    a.Normal(); a.Save()
    c.Normal(); c.Save()
    p.Normal(); p.Save()
    d.Other()
}
";
    let graph = read("go-aliases", &[("shop.go", types), ("use.go", calls)])?;
    let file = graph.file("use.go").context("missing use.go")?;
    let mut actual = Vec::new();
    for call in graph.references_of(file).iter().filter(|r| r.called) {
        let id = call.target.declaration().context("unlinked call")?;
        let owner = graph.declarations[id.index()].types.owner.context("method has no owner")?;
        actual.push((
            call.name.text.as_str(),
            graph.declarations[owner.index()].syntax.name.as_str(),
        ));
    }
    assert_eq!(
        actual,
        [
            ("w.Normal", "Wallet"),
            ("w.Save", "Wallet"),
            ("a.Normal", "Wallet"),
            ("a.Save", "Wallet"),
            ("c.Normal", "Wallet"),
            ("c.Save", "Wallet"),
            ("p.Normal", "Wallet"),
            ("p.Save", "Wallet"),
            ("d.Other", "Defined"),
        ]
    );
    Ok(())
}

#[test]
fn borrowed_aliases_keep_the_receivers_methods_across_references() -> Result<()> {
    let code = "
struct Wallet;
impl Wallet { fn save(&self) {} fn is_null(&self) {} }
type Double<'a> = &'a &'a Wallet;
type Raw = *const Wallet;
fn run(w: Double<'_>, raw: Raw) { w.save(); raw.is_null(); }
";
    let graph = read("borrowed-aliases", &[("lib.rs", code)])?;
    let methods = graph.references.iter().filter(|r| r.called).filter_map(|call| {
        let target = call.target.declaration()?;
        Some((call.name.text.as_str(), graph.declarations[target.index()].syntax.name.as_str()))
    });
    assert_eq!(methods.collect::<Vec<_>>(), [("w.save", "save")]);
    Ok(())
}

#[test]
fn file_lookup_handles_unsorted_inputs_before_assigning_ids() -> Result<()> {
    let graph =
        read("reversed", &[("z.rs", "pub fn go() {}"), ("lib.rs", "mod z; fn run(){ z::go(); }")])?;
    assert_eq!(graph.files.iter().map(|f| f.path.as_str()).collect::<Vec<_>>(), ["lib.rs", "z.rs"]);
    for file in &graph.files {
        assert!(graph.file(&file.path).is_some());
        for node in graph.declarations_of(file) {
            assert_eq!(graph.path(node), file.path);
        }
    }
    let source = graph.file("lib.rs").context("missing lib.rs")?;
    let call = graph.references_of(source).iter().find(|r| r.called).context("missing call")?;
    let function = call.target.declaration().context("missing target")?;
    assert_eq!(graph.path(&graph.declarations[function.index()]), "z.rs");
    Ok(())
}

#[test]
fn includes_and_calls_follow_their_written_order_even_on_one_line() -> Result<()> {
    let code = r#"const TEXT: &str = include_str!("data.txt");
fn before() {}
fn after() {}
fn run() { before(); let _ = include_str!("data.txt"); after(); }
"#;
    let graph = read("includes", &[("data.txt", "hello"), ("lib.rs", code)])?;
    let file = graph.file("lib.rs").context("missing lib.rs")?;
    let names: Vec<_> = graph
        .references_of(file)
        .iter()
        .map(|r| (u32::from(r.line), r.name.text.as_str()))
        .collect();
    assert_eq!(names, [(1, "data.txt"), (4, "before"), (4, "data.txt"), (4, "after")]);
    Ok(())
}

#[test]
fn one_link_cannot_account_for_two_calls_on_the_same_line() -> Result<()> {
    for (i, (calls, proven, uncertain)) in [
        ("w.save(); t.save();", 1, true),
        ("t.save(); w.save();", 1, true),
        ("w.save();\nt.save();", 1, true),
        ("w.save(); w.save();", 2, false),
        ("w.save(); w.save(); t.save();", 2, true),
    ]
    .into_iter()
    .enumerate()
    {
        let code = format!(
            "struct W;
impl W {{ fn save(&self) {{}} }}
trait Store {{ fn save(&self); }}
fn f<T: Store>(w: W, t: T) {{ {calls} }}"
        );
        let graph = read(&format!("occurrences-{i}"), &[("lib.rs", &code)])?;
        let file = graph.file("lib.rs").context("missing lib.rs")?;
        assert!(file.broken.is_none());
        assert_eq!(
            graph.references_of(file).iter().filter(|site| site.called).count(),
            proven,
            "{calls}"
        );
        assert_eq!(Unresolved::from(&graph).may_name(file, "save"), uncertain, "{calls}");
    }
    Ok(())
}

#[test]
fn manifest_references_keep_code_names_and_package_targets() -> Result<()> {
    let manifest = r#"[package]
name = "client"
[dependencies]
empty = { path = "../empty" }
local = { package = "wallet", path = "../wallet" }
missing = { path = "../absent" }
remote = { package = "remote-storage", version = "1" }
[build-dependencies]
build-tool = "1"
[dev-dependencies]
test-only = "1"
"#;
    let graph = read(
        "packages",
        &[
            ("a.rs", "struct First;"),
            ("client/Cargo.toml", manifest),
            ("empty/Cargo.toml", "[package]\nname = 'empty'\n"),
            ("wallet/Cargo.toml", "[package]\nname = 'wallet'\n"),
            ("wallet/src/lib.rs", "pub struct Wallet;"),
        ],
    )?;
    let file = graph.file("client/Cargo.toml").context("missing client")?;
    let root = graph.declarations_of(file).first().context("missing manifest root")?;
    let refs = graph.references_of(file);
    let names: Vec<_> = refs.iter().map(|r| (u32::from(r.line), r.name.module())).collect();
    assert_eq!(
        names,
        [(4, "empty"), (5, "local"), (6, "missing"), (7, "remote"), (9, "build_tool")]
    );
    for reference in refs {
        assert_eq!(reference.from, root.id);
        assert!(reference.imported && !reference.called && !reference.test);
    }
    for (reference, path) in refs.iter().zip(["empty/Cargo.toml", "wallet/src/lib.rs"]) {
        let entry = graph.file(path).context("missing dependency entry")?;
        assert_eq!(reference.target.declaration(), Some(graph.declarations_of(entry)[0].id));
    }
    assert_eq!(refs[2].target, Target::Unknown);
    assert_eq!(refs[3].target, Target::External("remote-storage".into()));
    assert_eq!(refs[4].target, Target::External("build-tool".into()));
    Ok(())
}

#[test]
fn manifests_skip_indirect_dependencies_and_fall_back_to_package_names() -> Result<()> {
    let graph = read(
        "names",
        &[
            (
                "go.mod",
                "module shop\nrequire example.org/db v1.0.0\nrequire example.org/log v1.0.0 // indirect\n",
            ),
            ("main.go", "package shop\n"),
            ("pyproject.toml", "[project]\nname = 'client'\ndependencies = ['acme-lib']\n"),
            ("shop.py", "pass\n"),
        ],
    )?;
    for (path, name) in [("go.mod", "example.org/db"), ("pyproject.toml", "acme-lib")] {
        let refs = graph.references_of(graph.file(path).context("missing manifest")?);
        assert_eq!(refs.len(), 1, "{path}");
        assert_eq!(refs[0].name.text, name);
        assert_eq!(refs[0].target, Target::External(name.into()));
    }
    Ok(())
}

#[test]
fn later_file_members_inherit_the_canonical_impl_owner() -> Result<()> {
    let code = "struct Wallet { balance: u32 }
type Account = Wallet;
impl Account { fn save(&self) {} }
";
    let graph = read("owners", &[("first.rs", "struct Other;"), ("wallet.rs", code)])?;
    let file = graph.file("wallet.rs").context("missing wallet")?;
    let nodes = graph.declarations_of(file);
    let wallet = nodes.iter().find(|n| n.syntax.kind == Kind::Struct).context("missing type")?;
    let members = graph.inside(wallet);
    for kind in [Kind::Field, Kind::Impl, Kind::Method] {
        let member = members.iter().find(|n| n.syntax.kind == kind).context("missing member")?;
        assert_eq!(member.types.owner, Some(wallet.id), "{kind:?}");
    }
    Ok(())
}

#[test]
fn a_constructor_parameter_property_belongs_to_the_class() -> Result<()> {
    let code = "class Wallet { constructor(readonly balance: number) {} }";
    let graph = read("properties", &[("first.ts", "class Other {}"), ("wallet.ts", code)])?;
    let file = graph.file("wallet.ts").context("missing wallet")?;
    let nodes = graph.declarations_of(file);
    let wallet = nodes.iter().find(|n| n.syntax.kind == Kind::Class).context("missing class")?;
    let field = nodes.iter().find(|n| n.syntax.kind == Kind::Field).context("missing field")?;
    let parent = field.syntax.parent.context("missing constructor")?;
    assert_eq!(graph.declarations[parent.index()].syntax.name, "constructor");
    assert_eq!(field.types.owner, Some(wallet.id));
    assert!(graph.inside(wallet).iter().any(|member| member.id == field.id));
    Ok(())
}
