//! Rust inherent methods on particular instantiations of a generic type.

use std::{fs, path::Path};

use anyhow::{Context as _, Result};
use download::Cache;
use graph::{Graph, Kind, Unresolved};
use source::{Builtins, Entry, Root};

fn read(path: &str, code: &str) -> Result<Graph> {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join("rust-specialization");
    fs::create_dir_all(&directory)?;
    fs::write(directory.join(path), code)?;
    let root = Root { here: directory.clone(), directory };
    let files = [Entry::File(path.to_owned())];
    let graph = Graph::from(Builtins::default().read(&files, &root, &Cache::locate()?)?);
    assert_eq!(graph.file(path).context("missing fixture")?.broken, None, "{path}");
    Ok(graph)
}

/// Each resolved selector and the line declaring its target, in call order.
fn calls(graph: &Graph) -> Vec<(&str, u32)> {
    let mut calls = Vec::new();
    for reference in graph.references.iter().filter(|r| r.called && r.name.text.contains('.')) {
        let Some(id) = reference.target.declaration() else { continue };
        let method = &graph.declarations[id.index()];
        assert_eq!(method.syntax.kind, Kind::Method);
        calls.push((reference.name.text.as_str(), method.syntax.lines.first.into()));
    }
    calls
}

#[test]
fn a_trait_method_can_precede_an_inherent_method_after_receiver_adjustments() -> Result<()> {
    for (name, inherent, competing, caller, certain) in [
        ("value_first", "&self", "self", "S", false),
        ("shared_first", "&mut self", "&self", "S", false),
        ("same_form", "&self", "&self", "S", true),
        ("inherent_first", "self", "&self", "S", true),
        ("borrowed", "&self", "self", "&S", true),
        ("already_mutable", "&mut self", "&self", "&mut S", true),
        ("borrowed_copy", "self", "&self", "&S", false),
    ] {
        let code = format!(
            "#[derive(Copy, Clone)] struct S;
impl S {{ fn save({inherent}) {{}} }}
trait Store {{ fn save({competing}); }}
impl Store for S {{ fn save({competing}) {{}} }}
fn f(mut s: {caller}) {{ s.save(); }}
"
        );
        let path = format!("{name}.rs");
        let graph = read(&path, &code)?;
        let file = graph.file(&path).context("missing fixture")?;
        let expected = if certain { vec![("s.save", 2)] } else { vec![] };
        assert_eq!(calls(&graph), expected, "{name}");
        assert_eq!(Unresolved::from(&graph).may_name(file, "save"), !certain, "{name}");
    }
    Ok(())
}

#[test]
fn only_competing_methods_on_the_same_receiver_can_block_a_link() -> Result<()> {
    let code = r"struct S;
struct Other;
trait Store: Sized { fn save(self) {} }
impl Store for S {}
impl S { fn save(&self) {} }
impl Other { fn save(&self) {} }
fn run(a: S, b: Other) { a.save(); b.save(); }
";
    let graph = read("default.rs", code)?;
    assert_eq!(calls(&graph), [("b.save", 6)]);
    Ok(())
}

#[test]
fn reference_impls_use_the_borrow_in_the_impl_and_in_the_method() -> Result<()> {
    let code = r"struct S;
trait Store: Sized { fn save(self) {} fn read(&self) {} fn tied(self) {} }
impl Store for &S {}
impl S { fn save(self) {} fn read(self) {} fn tied(&self) {} }
fn run(a: &S, b: S) { a.save(); b.save(); a.read(); a.tied(); }
";
    let graph = read("reference_impl.rs", code)?;
    assert_eq!(calls(&graph), [("b.save", 4), ("a.tied", 4)]);
    Ok(())
}

#[test]
fn borrowing_a_mutable_reference_precedes_dereferencing_it() -> Result<()> {
    let code = r"struct S;
trait Store { fn save(&self); }
impl Store for &mut S { fn save(&self) {} }
impl S { fn save(&self) {} }
fn run(a: &mut S, b: S) { a.save(); b.save(); }
";
    let graph = read("mutable_impl.rs", code)?;
    assert_eq!(calls(&graph), [("b.save", 4)]);
    Ok(())
}

#[test]
fn blanket_trait_methods_and_defaults_compete_only_when_earlier() -> Result<()> {
    let code = r"struct S;
trait Store: Sized { fn save(self); fn flush(self) {} fn read(&self) {} fn open() {} }
impl<U> Store for U { fn save(self) {} }
impl S { fn save(&self) {} fn flush(&self) {} fn read(&self) {} fn open(&self) {} }
fn run(a: S, b: S, c: &S) { a.save(); b.flush(); c.save(); c.read(); c.open(); }
";
    let graph = read("blanket_trait.rs", code)?;
    assert_eq!(calls(&graph), [("c.save", 4), ("c.read", 4), ("c.open", 4)]);
    Ok(())
}

#[test]
fn a_blanket_impl_on_a_reference_can_borrow_the_parameter_itself() -> Result<()> {
    let code = r"struct S;
trait Store: Sized { fn save(self) {} }
impl<U> Store for &U {}
impl S { fn save(&self) {} }
fn run(a: &mut S, b: S) { a.save(); b.save(); }
";
    let graph = read("borrowed_blanket.rs", code)?;
    assert_eq!(calls(&graph), [("b.save", 4)]);
    Ok(())
}

#[test]
fn a_private_blanket_trait_cannot_compete_outside_its_module() -> Result<()> {
    let code = r"struct S;
impl S { fn save(&self) {} }
mod hidden {
    trait Store: Sized { fn save(self) {} }
    impl<U> Store for U {}
    fn inside(a: super::S) { a.save(); }
}
fn outside(b: S) { b.save(); }
";
    let graph = read("private_blanket.rs", code)?;
    assert_eq!(calls(&graph), [("b.save", 2)]);
    Ok(())
}

#[test]
fn trait_functions_without_a_receiver_never_compete() -> Result<()> {
    let code = r"struct S;
trait Store { fn save(); fn open() {} }
impl Store for S { fn save() {} }
impl S { fn save(&self) {} fn open(&self) {} }
fn run(a: S) { a.save(); a.open(); }
";
    let graph = read("static_trait.rs", code)?;
    assert_eq!(calls(&graph), [("a.save", 4), ("a.open", 4)]);
    Ok(())
}

#[test]
fn different_spellings_of_a_const_do_not_prove_distinct_specializations() -> Result<()> {
    let code = r"struct W<const N: usize>;
impl W<8> { fn save(&self) {} fn read(&self) {} }
trait Store { fn save(self); }
impl Store for W<0x8> { fn save(self) {} }
fn run(a: W<8>) { a.read(); a.save(); }
";
    let graph = read("const_argument.rs", code)?;
    assert_eq!(calls(&graph), [("a.read", 2)]);
    Ok(())
}

#[test]
fn a_distinct_primitive_excludes_a_by_value_trait_default() -> Result<()> {
    let code = r"struct W<T>(T);
impl W<u8> { fn save(&self) {} }
trait Store: Sized { fn save(self) {} }
impl Store for W<u16> {}
fn run(a: W<u8>, b: W<u16>) { a.save(); b.save(); }
";
    let graph = read("distinct_primitives.rs", code)?;
    assert_eq!(calls(&graph), [("a.save", 2)]);
    Ok(())
}

#[test]
fn an_inherent_specialization_does_not_claim_trait_calls() -> Result<()> {
    let code = r"struct W<T>(T);
trait Store { fn save(&self); }
impl W<u8> { fn save(&self) {} }
impl Store for W<bool> { fn save(&self) {} }
type Flag = W<bool>;
type Byte = W<u8>;
fn run(p: Flag, q: W<bool>, a: &Byte, b: W<u8>) {
    p.save(); a.save(); b.save(); q.save();
}
";
    let graph = read("trait.rs", code)?;
    assert_eq!(calls(&graph), [("a.save", 3), ("b.save", 3)]);
    let file = graph.file("trait.rs").context("missing fixture")?;
    assert!(Unresolved::from(&graph).may_name(file, "save"));
    let nodes = graph.declarations_of(file);
    let owner = nodes.iter().find(|n| n.syntax.kind == Kind::Struct).context("missing W")?;
    let implementation =
        nodes.iter().find(|n| n.syntax.kind == Kind::Impl).context("missing impl")?;
    let method = nodes
        .iter()
        .find(|n| n.syntax.parent == Some(implementation.id))
        .context("missing save")?;
    assert_eq!(graph.signature(implementation), "impl W");
    assert_eq!(graph.signature(method), "method save()");
    assert_eq!(implementation.types.owner, Some(owner.id));
    assert_eq!(method.types.owner, Some(owner.id));
    Ok(())
}

#[test]
fn impl_aliases_and_borrowed_alias_chains_retain_their_arguments() -> Result<()> {
    let code = r"struct W<T>(T);
type Flag = W<bool>;
type Byte = W<u8>;
type Other = Byte;
type View<'a> = &'a Other;
impl Byte { fn save(&self) {} }
impl Flag { fn save(&self) {} }
fn run(a: W<bool>, b: &mut Byte, c: View<'_>, d: W<u8>, e: Flag) {
    a.save(); b.save(); c.save(); d.save(); e.save();
}
";
    assert_eq!(
        calls(&read("aliases.rs", code)?),
        [("a.save", 7), ("b.save", 6), ("c.save", 6), ("d.save", 6), ("e.save", 7)]
    );
    Ok(())
}

#[test]
fn blanket_impls_accept_generic_parameters_without_inferring_specializations() -> Result<()> {
    let code = r"struct W<T>(T);
impl<Item> W<Item> { fn any(&self) {} }
impl W<u8> { fn byte(&self) {} }
impl<T> W<Vec<T>> { fn nested(&self) {} }
type Alias<T> = W<T>;
trait Other { fn byte(&self) {} fn nested(&self) {} }
impl<T> Other for W<T> {}
fn run<T>(a: W<T>, b: Alias<T>, c: &W<Vec<u8>>, d: W<u8>) {
    a.any(); a.byte(); b.any(); b.byte();
    c.any(); c.nested(); c.byte(); d.nested(); d.byte();
}
";
    assert_eq!(
        calls(&read("blanket.rs", code)?),
        [("a.any", 2), ("b.any", 2), ("c.any", 2), ("d.byte", 3)]
    );
    Ok(())
}

#[test]
fn partially_specialized_or_constrained_impls_are_not_blanket_impls() -> Result<()> {
    let code = r"struct Pair<T, U = u8>(T, U);
impl<A, B> Pair<A, B> { fn both(&self) {} }
impl<T> Pair<T> { fn defaulted(&self) {} }
impl<T> Pair<T, T> { fn repeated(&self) {} }
impl<T: Copy, U> Pair<T, U> { fn bounded(&self) {} }
impl<T, U> Pair<T, U> where T: Copy { fn conditional(&self) {} }
trait Other {
    fn defaulted(&self) {} fn repeated(&self) {} fn bounded(&self) {} fn conditional(&self) {}
}
impl<T, U> Other for Pair<T, U> {}
fn run(a: Pair<String, bool>, b: Pair<u16>) {
    a.both(); a.defaulted(); a.repeated(); a.bounded(); a.conditional();
    b.both(); b.defaulted();
}
";
    assert_eq!(
        calls(&read("partial.rs", code)?),
        [("a.both", 2), ("b.both", 2), ("b.defaulted", 3)]
    );
    Ok(())
}

#[test]
fn argument_names_are_resolved_where_the_type_was_written() -> Result<()> {
    let code = r"struct W<T>(T);
struct Item;
impl W<Item> { fn save(&self) {} }
trait Other { fn save(&self) {} }
impl<T> Other for W<T> {}
fn generic<Item>(a: W<Item>) { a.save(); }
fn exact(b: W<Item>) { b.save(); }
mod nested {
    use super::{Other, W};
    struct Item;
    type Local = W<Item>;
    fn run(c: W<Item>, d: Local, e: W<super::Item>) { c.save(); d.save(); e.save(); }
}
";
    assert_eq!(calls(&read("names.rs", code)?), [("b.save", 3), ("e.save", 3)]);
    Ok(())
}
