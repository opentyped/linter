//! The program, run on a repository of its own.

use std::{
    fs::{create_dir_all, read_to_string, write},
    path::Path,
    process::Command,
};

use super::{http::Server, repository};
use anyhow::{Context as _, Result, ensure};
use serde_json::Value;
use tempfile::TempDir;

/// What it says when nothing is wrong.
const WELL: &str = "0 findings, 0 known, 0 excepted\n";

/// A repository where `low` uses `high`, and may not.
fn made(name: &str) -> Result<TempDir> {
    let directory = repository(name)?;
    let place = directory.path();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize()?;
    let root = root.display();
    let spec = format!(
        "language \"{root}/domain/parsing/languages/python.toml\"
rule \"uses\" \"{root}/target/wasm32-wasip2/release/uses.wasm\"

layer \"low\" \"low\" {{
    describe std \"what is general\"
    uses
}}
layer \"high\" \"high\" {{
    describe domain \"what this is about\"
    uses \"low\"
}}
"
    );
    let files = [
        ("arch/arch.spec", spec.as_str()),
        ("low/a.py", "from high.b import b\n\n\ndef a():\n    return b()\n"),
        ("high/b.py", "def b():\n    return 1\n"),
    ];
    for (path, text) in files {
        let path = place.join(path);
        create_dir_all(path.parent().context("it has no directory")?)?;
        write(path, text)?;
    }
    Ok(directory)
}

/// What it ends with, and all it says.
fn run(place: &Path, words: &[&str]) -> Result<(Option<i32>, String)> {
    let program = super::LINTER;
    let output = Command::new(program).arg("-C").arg(place).args(words).output()?;
    let says = [output.stdout, output.stderr].concat();
    Ok((output.status.code(), String::from_utf8(says)?))
}

#[test]
fn says_what_is_not_as_the_spec_says() -> Result<()> {
    let directory = made("checked")?;
    let place = directory.path();
    let (code, says) = run(place, &["check"])?;
    ensure!(code == Some(2) && says.contains("linter lock"), "{says}");
    run(place, &["fmt"])?;
    assert_eq!(run(place, &["lock"])?, (Some(0), "locked\n".to_owned()));
    let (code, says) = run(place, &["check"])?;
    ensure!(code == Some(1) && says.starts_with("low/a.py:1: `low` uses `high`"), "{says}");
    // Of a file that is well, nothing.
    assert_eq!(run(place, &["check", "high"])?.0, Some(0));
    let (_, says) = run(place, &["--json", "check"])?;
    let found: Value = serde_json::from_str(&says)?;
    assert_eq!(found["findings"][0]["rule"], "uses");
    // What was accepted is told no more, until it is gone.
    assert_eq!(run(place, &["accept"])?, (Some(0), "1 problems are accepted\n".to_owned()));
    assert_eq!(run(place, &["check"])?.0, Some(0));
    write(place.join("low/a.py"), "def a():\n    return 1\n")?;
    let (code, says) = run(place, &["check"])?;
    ensure!(code == Some(1) && says.contains("linter forget"), "{says}");
    run(place, &["forget"])?;
    assert_eq!(run(place, &["check"])?.0, Some(0));
    let arch = arch::Arch::open(place, &download::Cache::locate()?)?;
    assert_eq!(arch.read::<arch::Accepted>()?, Some(arch::Accepted::default()));
    assert!(!place.join("arch/arch.accepted").exists());
    Ok(())
}

/// What nothing lets off is not accepted: `accept` says so, and a check still tells it.
#[test]
fn accepts_nothing_firm() -> Result<()> {
    let directory = repository("firm")?;
    let place = directory.path();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize()?;
    let root = root.display();
    let spec = format!(
        "language \"{root}/domain/parsing/languages/rust.toml\"
rule \"whole\" \"{root}/target/wasm32-wasip2/release/whole.wasm\"

whole
"
    );
    let files = [
        ("arch/arch.spec", spec.as_str()),
        ("Cargo.toml", "[package]\nname = \"app\"\n"),
        ("src/lib.rs", "mod paint;\n"),
        ("src/paint.rs", "mod brush;\n\npub struct Paint;\n"),
        ("src/paint/brush.rs", "use super::Paint;\n\nimpl Paint {\n    fn stroke(&self) {}\n}\n"),
    ];
    for (path, text) in files {
        let path = place.join(path);
        create_dir_all(path.parent().context("it has no directory")?)?;
        write(path, text)?;
    }
    run(place, &["fmt"])?;
    run(place, &["lock"])?;
    let refused = "0 problems are accepted, and 1 are not: nothing lets them off, so fix them\n";
    assert_eq!(run(place, &["accept"])?, (Some(0), refused.to_owned()));
    let (code, says) = run(place, &["--json", "check"])?;
    let found: Value = serde_json::from_str(&says)?;
    ensure!(code == Some(1) && found["findings"][0]["firm"] == true, "{says}");
    Ok(())
}

/// What a language has its tests in is test code, and no spec has to say so.
#[test]
fn knows_test_code() -> Result<()> {
    let directory = made("tested")?;
    let place = directory.path();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize()?;
    let once = root.join("target/wasm32-wasip2/release/once.wasm");
    let spec = format!("rule \"once\" \"{}\"\nonce length=8\n", once.display());
    let path = place.join("arch/arch.spec");
    write(&path, read_to_string(&path)? + &spec)?;
    write(place.join("low/a.py"), "NAME = \"something\"\n")?;
    write(place.join("low/test_a.py"), "NAME = \"something\"\n")?;
    run(place, &["fmt"])?;
    run(place, &["lock"])?;
    assert_eq!(run(place, &["check"])?, (Some(0), WELL.to_owned()));
    write(place.join("low/b.py"), "NAME = \"something\"\n")?;
    let (_, says) = run(place, &["check"])?;
    assert!(says.starts_with("low/b.py:1: writes \"something\" again"), "{says}");
    Ok(())
}

/// Two layers that have the same files are one mistake, however many files those are.
#[test]
fn says_a_mistake_of_the_spec_once() -> Result<()> {
    let directory = made("twice")?;
    let place = directory.path();
    let path = place.join("arch/arch.spec");
    write(&path, read_to_string(&path)? + "layer \"all\" \"hi*\" { uses \"low\" }\n")?;
    write(place.join("low/a.py"), "")?;
    write(place.join("high/c.py"), "")?;
    run(place, &["fmt"])?;
    run(place, &["lock"])?;
    let (_, says) = run(place, &["check"])?;
    let wrong = "arch/arch.spec:13: `high` and `all` both have high/b.py and 1 more";
    assert!(says.starts_with(wrong) && says.contains("\n1 findings"), "{says}");
    Ok(())
}

/// A spec has one form: check says when it is in another, and fmt writes it so, as it was locked.
#[test]
fn writes_a_spec_in_its_form() -> Result<()> {
    let directory = made("formed")?;
    let place = directory.path();
    let path = place.join("arch/arch.spec");
    write(&path, read_to_string(&path)?.replace("    uses\n", "  uses\n"))?;
    run(place, &["lock"])?;
    let (code, says) = run(place, &["check"])?;
    assert!(code == Some(1) && says.contains("is not written as `linter fmt` writes it"), "{says}");
    assert_eq!(run(place, &["fmt"])?, (Some(0), "written in its form, and locked\n".to_owned()));
    assert_eq!(run(place, &["fmt"])?, (Some(0), "it is written so already\n".to_owned()));
    let (_, says) = run(place, &["check"])?;
    assert!(!says.contains("linter fmt"), "{says}");
    Ok(())
}

#[test]
fn says_what_there_is_and_where_things_go() -> Result<()> {
    let directory = made("told")?;
    let place = directory.path();
    run(place, &["fmt"])?;
    run(place, &["lock"])?;
    let (_, says) = run(place, &["overview"])?;
    assert!(says.contains("low [std]: what is general (1 files, 5 lines; uses high)"), "{says}");
    let (_, says) = run(place, &["place", "low/new.py"])?;
    assert!(says.contains("in low [std], as low:\n  uses\n"), "{says}");
    write(place.join("lost.py"), "")?;
    let (_, says) = run(place, &["gaps"])?;
    assert!(says.contains("in no layer:\n  lost.py"), "{says}");
    let (_, says) = run(place, &["describe", "uses"])?;
    assert!(says.starts_with("`uses`: "), "{says}");
    Ok(())
}

#[test]
fn a_directory_stands_for_its_files_only_where_it_has_no_other() -> Result<()> {
    let directory = made("folded")?;
    let place = directory.path();
    run(place, &["lock"])?;
    write(place.join("arch/notes.md"), "")?;
    create_dir_all(place.join("new"))?;
    write(place.join("new/a.py"), "")?;
    write(place.join("new/b.sql"), "")?;
    let (_, says) = run(place, &["gaps"])?;
    // The spec beside it is no gap, and yet it is in `arch/`: the directory does not stand for the note alone.
    assert!(says.contains("in no layer:\n  arch/notes.md\n  new/: 1 .py, 1 .sql\n"), "{says}");
    Ok(())
}

#[test]
fn shows_it_as_a_page() -> Result<()> {
    let directory = made("shown")?;
    let place = directory.path();
    run(place, &["fmt"])?;
    run(place, &["lock"])?;
    let server = Server::start(place)?;
    let map = server.get("/map.json", None, 200)?;
    assert_eq!(map["layers"], serde_json::json!(["low", "high"]));
    let files = map["files"].as_array().context("missing map files")?;
    let index =
        |path: &str| files.iter().position(|file| file["path"] == path).context("missing file");
    let caller = index("low/a.py")?;
    let target = index("high/b.py")?;
    // One import and one call resolve to the same declaration.
    assert_eq!(map["ties"], serde_json::json!([[caller, target, 2, true]]));
    let denied = server.get("/map.json", Some("elsewhere.example"), 403)?;
    assert_eq!(denied["kind"], "permission_denied");
    Ok(())
}

fn json_failure(args: &[&str]) -> Result<Value> {
    let output = Command::new(super::LINTER).args(args).output()?;
    ensure!(output.status.code() == Some(2));
    ensure!(output.stdout.is_empty());
    let text = String::from_utf8(output.stderr)?;
    ensure!(!text.contains("private-example"));
    let error: Value = serde_json::from_str(&text)?;
    ensure!(error["kind"] == "invalid_argument");
    Ok(error)
}

#[test]
fn unknown_arguments_stay_out_of_json() -> Result<()> {
    for args in [
        ["--json", "--private-example"],
        ["--private-example", "--json"],
        ["private-example", "--json"],
    ] {
        let error = json_failure(&args)?;
        ensure!(error["details"]["fields"].is_null());
    }
    Ok(())
}

#[test]
fn json_keeps_declared_fields_and_choices() -> Result<()> {
    let error = json_failure(&["workflow", "mark", "1", "1", "private-example", "--json"])?;
    let field = &error["details"]["fields"][0];
    ensure!(field["field"] == "<STATUS>");
    ensure!(field["message"] == "Expected active, done, skipped, blocked");
    let error = json_failure(&["--json", "ui", "--port", "private-example"])?;
    ensure!(error["details"]["fields"][0]["field"] == "--port <PORT>");
    Ok(())
}

#[test]
fn clap_keeps_native_output() -> Result<()> {
    let program = super::LINTER;
    for flag in ["--help", "--version"] {
        let output = Command::new(program).args(["--json", flag]).output()?;
        ensure!(output.status.success() && output.stderr.is_empty());
        ensure!(String::from_utf8(output.stdout)?.contains("linter"));
    }
    for suffix in [&[][..], &["--", "--json"][..]] {
        let output = Command::new(program).arg("--unknown").args(suffix).output()?;
        ensure!(output.status.code() == Some(2) && output.stdout.is_empty());
        ensure!(output.stderr.starts_with(b"error:"));
    }
    Ok(())
}

#[test]
fn help_reports_a_broken_output_pipe() -> Result<()> {
    let (reader, writer) = std::io::pipe()?;
    drop(reader);
    let status = Command::new(super::LINTER).arg("--help").stdout(writer).status()?;
    ensure!(status.code() == Some(2));
    Ok(())
}
