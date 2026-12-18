//! A spec in the one form it has: the same spec, with its comments, and the same again when it is written so.

use anyhow::Result;
use spec::Draft;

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
    let (before, after) = (WRITTEN.parse::<Draft>()?, formatted.parse::<Draft>()?);
    assert_eq!(before.checks().len(), after.checks().len());
    assert_eq!(before.layers().into_iter().count(), after.layers().into_iter().count());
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
