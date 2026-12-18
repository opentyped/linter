//! A spec in the one form it has: the same spec, with its comments, and the same again when it is written so.

use anyhow::Result;
use spec::{Spec, rule::Check};

const WRITTEN: &str = r#"// What it is held to.

layer "low" "low" {
  // The most general.
    uses
}
rule "uses" "uses.wasm"
language "rust.toml"


cycles   "files"
  // Each in one line.
files { only "src" "tests" }
unsaid "a" "b" "c" "d" "e" "f" "g" "h" "i" "j" "k" "l" "m" "n" "o" "p" "q" "r" "s" "t" "u" "v" "w" "x" "y" "z" path="all/**/*.rs" hint="say it elsewhere, \"please\""
tests "**/tests/**" // what is tested
// The end.
"#;

const FORMATTED: &str = r#"// What it is held to.

language "rust.toml"

rule "uses" "uses.wasm"

tests "**/tests/**" // what is tested

cycles "files"
// Each in one line.
files { only "src" "tests" }
unsaid "a" "b" "c" "d" "e" "f" "g" "h" "i" "j" "k" "l" "m" "n" "o" "p" "q" "r" "s" "t" "u" "v" "w" "x" "y" "z" \
    path="all/**/*.rs" hint="say it elsewhere, \"please\""

layer "low" "low" {
    // The most general.
    uses
}
// The end.
"#;

#[test]
fn a_spec_has_one_form() -> Result<()> {
    let formatted = spec::format(WRITTEN)?;
    assert_eq!(formatted, FORMATTED);
    assert_eq!(spec::format(&formatted)?, formatted);
    // It says what it said.
    let said = |text: &str| -> Result<(Vec<String>, Vec<String>)> {
        let spec = text.parse::<Spec>()?;
        let check =
            |check: &Check| format!("{} {} {:?}", check.chain(), check.rule(), check.setting());
        let mut checks: Vec<String> = spec.checks().iter().map(check).collect();
        // The form puts the checks of everything before the layers: which they are stays, not their order.
        checks.sort();
        let layers = spec.layers().all().into_iter().map(|(chain, _)| chain.to_string()).collect();
        Ok((checks, layers))
    };
    assert_eq!(said(WRITTEN)?, said(&formatted)?);
    Ok(())
}

#[test]
fn a_comment_stays_above_the_first_line_of_its_section() -> Result<()> {
    let formatted = spec::format("language \"a\"\n// The rules.\nrule \"x\" \"y\"\n")?;
    assert_eq!(formatted, "language \"a\"\n\n// The rules.\nrule \"x\" \"y\"\n");
    Ok(())
}

#[test]
fn what_is_refused_when_read_is_among_the_checks() -> Result<()> {
    let formatted = spec::format("model \"a\"\nx\nlanguage \"b\"\n")?;
    assert_eq!(formatted, "language \"b\"\n\nmodel \"a\"\nx\n");
    Ok(())
}

#[test]
fn lines_inside_stay_on_one_line_within_120_columns() -> Result<()> {
    // `files { only "…" }` is 17 columns and the path.
    let line = |path: &str| format!("files {{ only \"{path}\" }}\n");
    let fits = line(&"a".repeat(103));
    assert_eq!(fits.len(), 121);
    assert_eq!(spec::format(&fits)?, fits);
    let path = "a".repeat(104);
    assert_eq!(spec::format(&line(&path))?, format!("files {{\n    only \"{path}\"\n}}\n"));
    Ok(())
}
