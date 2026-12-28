//! A method's receiver is separate from its ordinary parameters and local names.

use std::{fs, path::Path};

use anyhow::{Context as _, Result};
use download::Cache;
use lang::{
    DeclarationId, Unit,
    unit::{
        Renumber as _,
        declaration::Kind,
        locals::{Receiver, Space},
    },
};
use source::{Builtins, Entry, Root};

fn read(path: &str, code: &str) -> Result<Unit> {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join("rust-receivers");
    fs::create_dir_all(&directory)?;
    fs::write(directory.join(path), code)?;
    let root = Root { here: directory.clone(), directory };
    let entries = [Entry::File(path.to_owned())];
    let mut code = Builtins::default().read(&entries, &root, &Cache::locate()?)?;
    let unit = code.files.pop().context("missing fixture")?.unit;
    assert_eq!(unit.error, None, "{path}");
    Ok(unit)
}

#[test]
fn receivers_follow_methods_without_becoming_parameters() -> Result<()> {
    use Receiver::{Mutable, Shared, Value};

    let unit = read(
        "forms.rs",
        r"
trait Read {
    fn read<'a>(& /* mut */ 'a self, n: u8);
    fn reset(self: &mut Self, n: u8) {}
    fn new(n: u8) -> Self;
}
impl Read for W<u8> {
    fn read(&self, n: u8) {}
    fn new(n: u8) -> Self { W(n) }
}
impl W<u8> {
    fn take(self, n: u8) {}
    fn bind(mut /* & */ self, n: u8) {}
    fn edit(&mut self, n: u8) {}
    fn borrow<'a>(&'a /* self */ mut self, n: u8) {}
    fn owned(self: Self, n: u8) {}
    fn rebind(mut self: &Self, n: u8) {}
    fn view<'a>(self: &'a /* mut */ Self, n: u8) {}
    fn change(self: & /* self */ mut Self, n: u8) {}
    fn boxed(self: Box<Self>, n: u8) {}
    fn other(self: &Other, n: u8) {}
    fn make(n: &Self) -> Self { W(n.0) }
}
",
    )?;
    let expected = [
        ("read", Some(Shared)),
        ("reset", Some(Mutable)),
        ("new", None),
        ("read", Some(Shared)),
        ("new", None),
        ("take", Some(Value)),
        ("bind", Some(Value)),
        ("edit", Some(Mutable)),
        ("borrow", Some(Mutable)),
        ("owned", Some(Value)),
        ("rebind", Some(Shared)),
        ("view", Some(Shared)),
        ("change", Some(Mutable)),
        ("boxed", None),
        ("other", None),
        ("make", None),
    ];
    let moved = unit.locals.clone().after(100);
    assert_eq!(unit.locals.names().count(), 0);
    let mut methods = Vec::new();
    for (id, declaration) in (0..).map(DeclarationId::from).zip(&unit.declarations) {
        let receiver = unit.locals.receiver(id);
        assert_eq!(moved.receiver(id), None);
        assert_eq!(moved.receiver(id.after(100)), receiver);
        if declaration.kind != Kind::Method {
            assert_eq!(receiver, None);
            continue;
        }
        let name = declaration.name.as_str();
        let signature = &declaration.signature;
        assert_eq!(signature.params.len(), 1, "{name}");
        let param = &signature.params[0];
        assert_eq!(param.name, "n");
        let ty = if name == "make" { "&Self" } else { "u8" };
        assert_eq!(param.written.as_ref().context("missing parameter type")?.text, ty);
        let parent = declaration.parent.context("missing method parent")?;
        if unit.declarations[parent.index()].kind == Kind::Impl {
            assert_eq!(signature.is_static, matches!(name, "new" | "make"), "{name}");
        }
        methods.push((name, receiver));
    }
    assert_eq!(methods, expected);
    Ok(())
}

#[test]
fn trait_impls_keep_owner_arguments_even_when_all_methods_are_inherited() -> Result<()> {
    let unit = read(
        "owners.rs",
        r"
struct W<T>(T);
trait Store { fn save(&self) {} }
impl Store for W<u8> { fn save(&self) {} }
impl Store for W<bool> {}
",
    )?;
    let moved = unit.locals.after(100);
    let mut owners = Vec::new();
    for (id, declaration) in (0..).map(DeclarationId::from).zip(&unit.declarations) {
        if declaration.kind == Kind::Struct {
            assert!(moved.holds(id.after(100), Space::Type, "T", 0));
            assert!(!moved.holds(id, Space::Type, "T", 0));
        }
        if declaration.kind == Kind::Impl {
            assert_eq!(declaration.name, "W");
            assert_eq!(declaration.signature.implements, ["Store"]);
            assert_eq!(moved.impl_owner(id), None);
            owners.push(moved.impl_owner(id.after(100)));
        }
        if declaration.kind == Kind::Method {
            assert!(declaration.signature.params.is_empty());
            assert_eq!(moved.receiver(id.after(100)), Some(Receiver::Shared));
        }
    }
    assert_eq!(owners, [Some("W<u8>"), Some("W<bool>")]);
    Ok(())
}
