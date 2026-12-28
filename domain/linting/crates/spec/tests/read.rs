//! A spec, read: what each line means, or why it does not read, at its line.

use anyhow::Result;
use position::Line;
use spec::{
    Layer, Spec,
    layer::{Description, Level},
};

fn refused(text: &str) -> String {
    text.parse::<Spec>()
        .and_then(Spec::finished)
        .err()
        .map_or_else(|| "accepted".to_owned(), |mistake| mistake.to_string())
}

#[test]
fn mistakes_name_their_line() {
    assert!(refused("\nnames case=\"snake\"").starts_with("stopslop.spec:2: no `rule \"names\""));
    assert!(refused("layer \"a\"").starts_with("stopslop.spec:1"));
    assert!(
        refused("rule \"x\" \"x.wasm\"\nx {\n except \"a.rs\"\n}")
            .starts_with("stopslop.spec:3: `except` needs a reason")
    );
    assert!(refused("tests \"a\" { except \"b\" reason=\"c\" }").contains("nothing inside"));
    assert!(refused("rule \"x\" \"x.wasm\" { write \"a\" }").contains("may only be allowed"));
    assert!(
        refused("layer \"a\" \"a\" {\n language \"x\"\n}")
            .starts_with("stopslop.spec:2: `language` belongs outside")
    );
    assert!(refused("layer \"a\" {").starts_with("stopslop.spec:1"));
    assert!(refused("rule \"x\" \"x.wasm\" { run \" \" }").contains("the commands"));
    assert!(
        refused("language \"a\"\nlanguage \"a\"")
            .starts_with("stopslop.spec:2: language `a` is given twice")
    );
    assert!(refused("rule \"layer\" \"x.wasm\"").contains("the spec's own word"));
}

#[test]
fn model_is_not_said_anywhere() {
    assert!(refused("model \"a\"").contains("since 0.1.4"));
    assert!(refused("layer \"a\" \"a\" { model \"a\" }").contains("since 0.1.4"));
}

#[test]
fn a_check_gives_its_rule_only_what_it_reads() {
    let check = |values: &str| refused(&format!("rule \"r\" \"r.wasm\"\nr {values}"));
    assert!(check("#null").starts_with("stopslop.spec:2: `#null` says nothing"));
    assert!(check("#inf").contains("no whole number"));
    assert!(check("123456789012345678901234567890").contains("no whole number"));
    assert!(check("(u8)1").contains("`(u8)` is read by nothing"));
    assert!(check("a=1 a=2").contains("says `a=` twice"));
    assert_eq!(check("\"a\" 1 2.5 #true { b #false; except \"c\" reason=\"d\" }"), "accepted");
}

#[test]
fn describe_at_the_top_is_a_check() -> Result<()> {
    let spec: Spec = "describe \"a\"".parse()?;
    assert_eq!(
        spec.undeclared().map(|check| check.rule().as_str()).collect::<Vec<_>>(),
        ["describe"]
    );
    Ok(())
}

#[test]
fn checks_know_their_layers() -> Result<()> {
    let text = "rule \"r\" \"r.wasm\"\nlayer \"a\" \"a\" {\n layer \"b\" \"b\" {\n  r 1 x=#true { y }\n }\n}";
    let spec: Spec = text.parse()?;
    let check = &spec.checks()[0];
    assert_eq!(
        (check.chain().to_string(), check.line().number()),
        ("a/b".to_owned(), Line::from(4))
    );
    assert_eq!(check.setting().inside()[0].name(), "y");
    let described = |inside: &str| format!("layer \"a\" \"a\" {{ {inside} }}");
    for wrong in ["describe", "describe \" \"", "describe std", "describe a b \"c\""] {
        assert!(refused(&described(wrong)).contains("what it is for"), "{wrong}");
    }
    assert!(refused(&described("describe core \"a\"")).contains("std, external, domain"));
    assert!(refused(&described("describe \"a\"; describe \"b\"")).contains("twice"));
    let spec: Spec =
        described("describe domain \"what it is about\"; layer \"b\" \"b\"").parse()?;
    let layer = spec.layers().into_iter().next();
    assert_eq!(layer.and_then(Layer::description).map(Description::what), Some("what it is about"));
    assert_eq!(layer.and_then(Layer::level), Some(Level::Domain));
    // One inside is as general as the nearest around it that says so.
    assert_eq!(
        layer.and_then(|layer| layer.inner().first()).and_then(Layer::level),
        Some(Level::Domain)
    );
    Ok(())
}
