//! Rust method calls through parameters and the bindings that hide them.

use std::{fs, path::Path};

use anyhow::{Context as _, Result};
use download::Cache;
use graph::{Graph, Kind, ParamType};
use source::{Builtins, Entry, Root};

fn write_and_read(path: &str, code: &str) -> Result<Graph> {
    project(path, &[(path, code)])
}

fn project(name: &str, files: &[(&str, &str)]) -> Result<Graph> {
    let directory =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}-{}", std::process::id()));
    fs::create_dir(&directory)?;
    let result = write_and_read_files(&directory, files);
    let cleanup = fs::remove_dir_all(&directory);
    let graph = result?;
    cleanup?;
    for &(path, _) in files {
        assert_eq!(graph.file(path).context("missing fixture")?.broken, None, "{path}");
    }
    Ok(graph)
}

fn write_and_read_files(directory: &Path, files: &[(&str, &str)]) -> Result<Graph> {
    let mut entries = Vec::new();
    for &(path, code) in files {
        let file = directory.join(path);
        fs::create_dir_all(file.parent().context("missing fixture directory")?)?;
        fs::write(file, code)?;
        entries.push(Entry::File(path.to_owned()));
    }
    let root = Root { here: directory.to_owned(), directory: directory.to_owned() };
    Ok(Graph::from(Builtins::default().read(&entries, &root, &Cache::locate()?)?))
}

fn wallet_calls(graph: &Graph) -> Result<Vec<(u32, &str)>> {
    let wallet = graph
        .declarations
        .iter()
        .find(|node| node.syntax.kind == Kind::Struct && node.syntax.name == "Wallet")
        .context("missing Wallet")?;
    let mut calls = Vec::new();
    for reference in graph.references.iter().filter(|r| r.name.text.starts_with("p.")) {
        let id = reference.target.declaration().context("unresolved selector")?;
        let method = &graph.declarations[id.index()];
        assert!(reference.called);
        assert_eq!(method.syntax.kind, Kind::Method);
        assert_eq!(method.types.owner, Some(wallet.id));
        assert_eq!(reference.name.text, format!("p.{}", method.syntax.name));
        calls.push((reference.line.into(), method.syntax.name.as_str()));
    }
    Ok(calls)
}

#[test]
fn rust_explicit_self_is_a_receiver_and_not_an_argument() -> Result<()> {
    let code = r"struct Wallet;
impl Wallet {
    fn save(self: &Self) {}
    fn edit(self: &mut Self, amount: u8) {}
    fn check(/* receiver */ &self) {}
}
fn run(p: &mut Wallet) {
    p.save();
    p.edit(1);
    p.check();
}
";
    let graph = write_and_read("explicit.rs", code)?;
    assert_eq!(wallet_calls(&graph)?, [(8, "save"), (9, "edit"), (10, "check")]);
    for method in graph.declarations.iter().filter(|d| d.syntax.kind == Kind::Method) {
        let signature = &method.syntax.signature;
        assert!(!signature.is_static);
        let params: Vec<_> = signature.params.iter().map(|p| p.name.as_str()).collect();
        let expected: &[&str] = if method.syntax.name == "edit" { &["amount"] } else { &[] };
        assert_eq!(params, expected, "{}", method.syntax.name);
    }
    Ok(())
}

#[test]
fn rust_comments_do_not_turn_associated_functions_into_methods() -> Result<()> {
    let code = r"struct Wallet;
impl Wallet {
    fn open(/* no arguments */) {}
    fn copy(// input
        other: &Wallet) {}
    fn new(#[allow(unused)] amount: u8) {}
}
fn run(p: &Wallet) { p.open(); p.copy(p); p.new(1); }
";
    let graph = write_and_read("associated.rs", code)?;
    assert!(wallet_calls(&graph)?.is_empty());
    let methods = graph.declarations.iter().filter(|d| d.syntax.kind == Kind::Method);
    let statics: Vec<_> =
        methods.filter(|d| d.syntax.signature.is_static).map(|d| d.syntax.name.as_str()).collect();
    assert_eq!(statics, ["open", "copy", "new"]);
    Ok(())
}

#[test]
fn rust_trait_declarations_do_not_supply_inherent_methods() -> Result<()> {
    let code = r"trait Store {
    fn save(&self);
    fn flush(&self) {}
}
struct Wallet;
impl Wallet { fn save(&self) {} }
fn concrete(p: &Wallet) { p.save(); }
fn abstract_store(p: &Store) { p.save(); p.flush(); }
";
    assert_eq!(wallet_calls(&write_and_read("trait.rs", code)?)?, [(7, "save")]);

    let own = "impl Wallet { fn save(&self) {} }";
    let store = "impl Store for Wallet { fn save(&self) {} }";
    let other = "impl Other for Wallet { fn save(&self) {} }";
    for (a, b, expected) in [(store, own, &[5, 5][..]), (own, store, &[4, 4]), (store, other, &[])]
    {
        let code = format!(
            "struct Wallet;\ntrait Store {{ fn save(&self); }}\ntrait Other {{ fn save(&self); }}\n{a}\n{b}\nfn use_it(p: &Wallet) {{ Wallet::save(p); p.save(); }}"
        );
        let project = write_and_read("associated_calls.rs", &code)?;
        let calls = project.references.iter().filter(|r| r.called);
        let resolved: Vec<_> = calls
            .filter_map(|r| r.target.declaration())
            .map(|id| u32::from(project.declarations[id.index()].syntax.lines.first))
            .collect();
        assert_eq!(resolved, expected, "{code}");
    }

    let code = r"struct Wallet;
trait Store { fn save(&self); }
impl Store for Wallet { fn save(&self) {} }
impl Wallet {
    fn save(&mut self) {}
    fn read(&self) { self.save(); }
    fn write(&mut self) { self.save(); }
    fn consume(mut self) { self.save(); }
}
fn compare(p: &mut Wallet) { p.save(); Wallet::save(p); }
";
    let project = project("trait-methods", &[("borrowed.rs", code)])?;
    let own: Vec<(u32, u32)> = project
        .references
        .iter()
        .filter(|reference| reference.called)
        .filter_map(|reference| {
            let target = reference.target.declaration()?;
            Some((
                reference.line.into(),
                project.declarations[target.index()].syntax.lines.first.into(),
            ))
        })
        .collect();
    assert_eq!(own, [(7, 5), (10, 5), (10, 5)]);
    Ok(())
}

#[test]
fn rust_reexports_keep_the_implementation_file_when_the_method_is_uncertain() -> Result<()> {
    let calls = "use super::Value;
pub fn make() { let _ = Value::from(1u8); let _ = Value::default(); }";
    let values = "#[derive(Default)]
pub struct Value;
impl From<u8> for Value { fn from(_: u8) -> Self { Value } }
impl From<u16> for Value { fn from(_: u16) -> Self { Value } }";
    let graph = project(
        "rust-reexports",
        &[
            ("Cargo.toml", "[package]\nname='testshop'\nversion='0.1.0'\nedition='2024'\n"),
            ("src/lib.rs", "mod values; pub use values::Value; mod calls;"),
            ("src/values.rs", values),
            ("src/calls.rs", calls),
        ],
    )?;
    let mut found = Vec::new();
    for (from, to, reference) in graph::Ties::references(&graph) {
        if graph.files[from.index()].path != "src/calls.rs" || u32::from(reference.line) != 2 {
            continue;
        }
        let via = reference.target.file().context("missing export")?;
        assert_eq!(graph.files[via.index()].path, "src/lib.rs");
        assert_eq!(graph.files[to.index()].path, "src/values.rs", "{}", reference.name.text);
        found.push((
            reference.name.text.as_str(),
            reference.called,
            reference.target.declaration().is_some(),
        ));
    }
    assert_eq!(found, [("super::Value::from", true, false), ("super::Value", false, true)]);
    Ok(())
}

#[test]
fn rust_borrowed_and_generic_aliases_use_the_outer_declared_type() -> Result<()> {
    let code = r"struct Wallet<T = u8>(T);
impl<T> Wallet<T> { fn save(&self) {} }
type Ref<'a> = &'a Wallet;
type Coins = Wallet<u8>;
type Borrowed<'a> = &'a mut Coins;
fn borrowed(p: Ref<'_>) { p.save(); }
fn coins(p: &Coins) { p.save(); }
fn chained(p: Borrowed<'_>) { p.save(); }
type Nested<'a> = &'a Wallet<Vec<u8>>;
fn nested(p: Nested<'_>) { p.save(); }
";
    let graph = write_and_read("borrowed.rs", code)?;
    assert_eq!(wallet_calls(&graph)?, [(6, "save"), (7, "save"), (8, "save"), (10, "save")]);
    let wallet = graph
        .declarations
        .iter()
        .find(|d| d.syntax.kind == Kind::Struct)
        .context("missing Wallet")?;
    for caller in graph.declarations.iter().filter(|d| d.syntax.kind == Kind::Function) {
        assert_eq!(caller.types.params, [ParamType::Of(wallet.id)], "{}", caller.syntax.name);
    }
    Ok(())
}

#[test]
fn rust_impl_on_an_alias_is_visible_through_the_original_type_and_other_aliases() -> Result<()> {
    let code = r"struct Wallet;
type Alias = Wallet;
type Other = Alias;
impl Alias { fn save(&self) {} }
fn original(p: &Wallet) { p.save(); }
fn alias(p: Alias) { p.save(); }
fn other(p: Other) { p.save(); }
";
    assert_eq!(
        wallet_calls(&write_and_read("alias_impl.rs", code)?)?,
        [(5, "save"), (6, "save"), (7, "save")]
    );
    Ok(())
}

#[test]
fn rust_aliases_do_not_turn_ambiguous_or_cyclic_methods_into_unique_ones() -> Result<()> {
    let code = r"struct Wallet;
type Alias = Wallet;
impl Wallet { fn save(&self) {} fn unique(&self) {} }
impl Alias { fn save(&self) {} }
type First = Second;
type Second = First;
impl First { fn save(&self) {} }
fn original(p: Wallet) { p.save(); }
fn alias(p: Alias) { p.save(); p.unique(); }
fn cycle(p: Second) { p.save(); }
";
    assert_eq!(wallet_calls(&write_and_read("ambiguous.rs", code)?)?, [(9, "unique")]);
    Ok(())
}

#[test]
fn rust_aliases_never_guess_from_a_type_argument_or_projected_type() -> Result<()> {
    let code = r"struct Wallet<T = u8>(T);
impl<T> Wallet<T> { fn save(&self) {} }
struct Card;
impl Card { fn swipe(&self) {} }
type Wrapped = Wallet<Card>;
type Many<'a> = &'a [Wallet];
type Projected = Wallet<u8>::Item;
type Generic<Wallet> = Wallet;
fn outer(p: Wrapped) { p.save(); p.swipe(); }
fn slice(p: Many<'_>) { p.save(); }
fn projected(p: Projected) { p.save(); }
fn generic(p: Generic<Card>) { p.save(); p.swipe(); }
type Associated = Wallet<u8>::Item<Card>;
fn associated(p: Associated) { p.save(); p.swipe(); }
";
    assert_eq!(wallet_calls(&write_and_read("outer.rs", code)?)?, [(9, "save")]);
    Ok(())
}

#[test]
fn rust_aliases_resolve_in_the_declaring_module_and_keep_method_visibility() -> Result<()> {
    let code = r"mod store {
    pub struct Wallet<T>(T);
    pub type Coins = Wallet<u8>;
    impl Coins { pub fn save(&self) {} fn hide(&self) {} }
}
struct Wallet;
impl Wallet { fn save(&self) {} }
type Ref<'a> = &'a store::Coins;
fn run(p: Ref<'_>) { p.save(); p.hide(); }
";
    assert_eq!(wallet_calls(&write_and_read("module_alias.rs", code)?)?, [(9, "save")]);
    Ok(())
}

#[test]
fn rust_duplicate_alias_names_in_one_scope_are_ambiguous() -> Result<()> {
    let code = r"struct Wallet;
struct Card;
impl Wallet { fn save(&self) {} }
type Payment = Wallet;
type Payment = Card;
type Alias = Payment;
fn ambiguous(p: Alias) { p.save(); }
fn known(p: Wallet) { p.save(); }
";
    assert_eq!(wallet_calls(&write_and_read("duplicate_alias.rs", code)?)?, [(8, "save")]);
    Ok(())
}

#[test]
fn rust_block_imports_cannot_retype_a_parameter() -> Result<()> {
    let code = r"struct W;
impl W { fn save(&self) {} }
struct C;
impl C { fn save(&self) {} }
fn f(p: W) {
    { use crate::C as W; let _ = W; }
    p.save();
}
fn control(p: W) {
    { use crate::C as D; let _ = D; }
    p.save();
}
";
    let manifest = "[package]\nname='testshop'\nversion='0.1.0'\nedition='2024'\n";
    let graph = project("rust-imports", &[("Cargo.toml", manifest), ("src/lib.rs", code)])?;
    let find = |kind, name: &str| {
        graph
            .declarations
            .iter()
            .find(|d| d.syntax.kind == kind && d.syntax.name == name)
            .with_context(|| format!("missing {name}"))
    };
    let w = find(Kind::Struct, "W")?;
    let c = find(Kind::Struct, "C")?;
    let save = graph.inside(w).into_iter().find(|d| d.syntax.name == "save").context("W.save")?;
    for name in ["f", "control"] {
        let caller = find(Kind::Function, name)?;
        assert_eq!(caller.types.params, [ParamType::Of(w.id)], "{name}");
        let sites = graph.references.iter().filter(|r| r.from == caller.id);
        let targets: Vec<_> =
            sites.map(|r| (r.name.text.as_str(), r.target.declaration())).collect();
        assert_eq!(
            targets,
            [
                ("W", Some(w.id)),
                ("crate::C", Some(c.id)),
                ("crate::C", Some(c.id)),
                ("p.save", Some(save.id)),
            ],
            "{name}"
        );
    }
    Ok(())
}

#[test]
fn rust_return_types_ignore_body_imports_but_keep_generic_parameters() -> Result<()> {
    let code = r"struct A(u8);
struct B(u8);
fn direct() -> A { use crate::B as A; let _: A = A(2); crate::A(1) }
fn wrapped(s: A)
    -> Option<A>
{
    use crate::B as A;
    let _: A = A(2);
    Some(s)
}
fn generic<A>(s: A) -> Result<A, B> { use crate::A as B; let _ = B(2); Ok(s) }
";
    let manifest = "[package]\nname='returns'\nversion='0.1.0'\nedition='2024'\n";
    let graph = project("rust-return-imports", &[("Cargo.toml", manifest), ("src/lib.rs", code)])?;
    let named = |name: &str| {
        graph
            .declarations
            .iter()
            .find(|d| d.syntax.name == name)
            .with_context(|| format!("missing {name}"))
    };
    let (a, b) = (named("A")?.id, named("B")?.id);
    let direct = named("direct")?;
    let wrapped = named("wrapped")?;
    let generic = named("generic")?;
    assert_eq!(direct.types.makes, Some(a));
    assert_eq!(wrapped.types.makes, Some(a));
    assert_eq!(wrapped.types.params, [ParamType::Of(a)]);
    assert_eq!(generic.types.makes, None);
    let targets = |from| {
        graph
            .references
            .iter()
            .filter(|r| r.from == from && !r.imported)
            .map(|r| (r.name.text.as_str(), r.target.declaration(), r.called))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        targets(direct.id),
        [
            ("A", Some(a), false),
            ("crate::B", Some(b), false),
            ("crate::B", Some(b), true),
            ("crate::A", Some(a), true),
        ]
    );
    assert_eq!(
        targets(wrapped.id),
        [
            ("A", Some(a), false),
            ("Option", None, false),
            ("A", Some(a), false),
            ("crate::B", Some(b), false),
            ("crate::B", Some(b), true),
            ("Some", None, true),
        ]
    );
    assert_eq!(
        targets(generic.id),
        [
            ("Result", None, false),
            ("B", Some(b), false),
            ("crate::A", Some(a), true),
            ("Ok", None, true),
        ]
    );
    Ok(())
}

#[test]
fn rust_signature_imports_keep_their_module_when_the_body_shadows_them() -> Result<()> {
    let code = r"mod left;
mod right;
struct Client;
impl Client {
    fn run<'a>(&self, p: &'a W) -> &'a W { let _: W = W; use right::Wallet as W; p.save(); p }
}
fn glob(p: Wallet) -> Wallet {
    use right::*; let _ = Wallet; p.save(); p
}
use left::Wallet as W;
use left::*;
";
    let wallet = "pub struct Wallet; impl Wallet { pub fn save(&self) {} }";
    let graph = project(
        "rust-import-modules",
        &[("left.rs", wallet), ("lib.rs", code), ("right.rs", wallet)],
    )?;
    let sites = graph.references.iter().filter(|r| r.called || matches!(u32::from(r.line), 5 | 7));
    let mut paths = Vec::new();
    for site in sites {
        let id = site.target.declaration().context("unresolved import or call")?;
        paths.push((site.name.text.as_str(), graph.path(&graph.declarations[id.index()])));
    }
    assert_eq!(
        paths,
        [
            ("left::Wallet", "left.rs"),
            ("left::Wallet", "left.rs"),
            ("right::Wallet", "right.rs"),
            ("right::Wallet", "right.rs"),
            ("right::Wallet", "right.rs"),
            ("p.save", "left.rs"),
            ("Wallet", "left.rs"),
            ("Wallet", "left.rs"),
            ("p.save", "left.rs"),
        ]
    );
    Ok(())
}

#[test]
fn rust_inline_import_aliases_keep_the_same_owner_as_the_qualified_type() -> Result<()> {
    let code = r"mod db { pub struct Wallet; impl Wallet { pub fn save(&self) {} } }
use db::Wallet as A;
type B = A;
fn imported(p: A) { p.save(); }
fn aliased(p: B) { p.save(); }
fn qualified(p: db::Wallet) { p.save(); }
use ::db::Wallet as External;
fn external(p: External) { p.save(); }
";
    let graph = write_and_read("inline_import.rs", code)?;
    let imports = graph.references.iter().filter(|r| r.imported);
    let local: Vec<_> = imports.map(|r| r.target.declaration().is_some()).collect();
    assert_eq!(local, [true, false], "only the relative import names the inline module");
    assert_eq!(wallet_calls(&graph)?, [(4, "save"), (5, "save"), (6, "save")]);
    Ok(())
}

fn check_scope(path: &str, run: &str, expected: &[(u32, &str)]) -> Result<()> {
    let code = format!(
        "{run}
struct Wallet;
struct Card;
impl Wallet {{
    fn save(&self) -> bool {{ true }}
    fn card(&self) -> Option<Card> {{ None }}
}}
impl Card {{ fn save(&self) -> bool {{ false }} }}
"
    );
    assert_eq!(wallet_calls(&write_and_read(path, &code)?)?, expected);
    Ok(())
}

#[test]
fn rust_match_bindings_hide_parameters_in_guards_and_arm_bodies() -> Result<()> {
    let run = r"fn run(p: &Wallet) {
    match p.card() {
        Some(p) if p.save() => p.save(),
        _ => p.save(),
    };
    p.save();
}";
    check_scope("guard.rs", run, &[(2, "card"), (4, "save"), (6, "save")])
}

#[test]
fn rust_let_bindings_in_guards_end_with_their_arm() -> Result<()> {
    let run = r"fn run(p: &Wallet) {
    match () {
        _ if let Some(p) = p.card() => p.save(),
        _ if let Some(p) = p.card() && p.save() => p.save(),
        _ => p.save(),
    };
    p.save();
}";
    check_scope("guard_let.rs", run, &[(3, "card"), (4, "card"), (5, "save"), (7, "save")])
}

#[test]
fn rust_if_let_chains_hide_parameters_after_the_initializer_until_else() -> Result<()> {
    let run = r"fn run(p: &Wallet) {
    if p.save()
        && let Some(p) = p.card()
        && p.save()
    {
        p.save();
    } else {
        p.save();
    }
    p.save();
}";
    check_scope("branch.rs", run, &[(2, "save"), (3, "card"), (8, "save"), (10, "save")])
}

#[test]
fn rust_while_let_chains_restore_parameters_after_the_loop() -> Result<()> {
    let run = r"fn run(p: &Wallet) {
    while let Some(p) = p.card() && p.save() {
        p.save();
    }
    p.save();
}";
    check_scope("loop.rs", run, &[(2, "card"), (5, "save")])
}
