//! The program, run on a repository of its own.

use std::{
    fmt::{self, Display, Formatter},
    fs::{create_dir_all, read_to_string, write},
    path::Path,
    process::Command,
    str::FromStr,
};

use super::{http::Server, repository};
use anyhow::{Context as _, Result, ensure};
use serde_json::{Value, json};
use spec::{Lock, Spec, Stored};
use tempfile::TempDir;

/// What it says when nothing is wrong.
const WELL: &str = "0 findings, 0 excepted\n";

// Write an opaque row as an older client would, without depending on its parser.
struct LegacyRecord(String);

impl Stored for LegacyRecord {
    const FILE: &'static str = "stopslop/stopslop.accepted";
}

impl FromStr for LegacyRecord {
    type Err = anyhow::Error;

    fn from_str(text: &str) -> Result<Self> {
        Ok(Self(text.to_owned()))
    }
}

impl Display for LegacyRecord {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.write_str(&self.0)
    }
}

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
        ("stopslop/stopslop.spec", spec.as_str()),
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
    let program = super::STOPSLOP;
    let output = Command::new(program).arg("-C").arg(place).args(words).output()?;
    let says = [output.stdout, output.stderr].concat();
    Ok((output.status.code(), String::from_utf8(says)?))
}

#[test]
fn says_what_is_not_as_the_spec_says() -> Result<()> {
    let directory = made("checked")?;
    let place = directory.path();
    let (code, says) = run(place, &["check"])?;
    ensure!(code == Some(2) && says.contains("stopslop lock"), "{says}");
    run(place, &["fmt"])?;
    assert_eq!(run(place, &["lock"])?, (Some(0), "locked\n".to_owned()));
    let (code, says) = run(place, &["check"])?;
    ensure!(code == Some(1) && says.starts_with("low/a.py:1: `low` uses `high`"), "{says}");
    assert!(says.ends_with("1 findings, 0 excepted\n"), "{says}");
    // Of a file that is well, nothing.
    assert_eq!(run(place, &["check", "high"])?.0, Some(0));
    for retired in ["accept", "forget"] {
        let (code, says) = run(place, &["--json", retired])?;
        assert_eq!(code, Some(2), "{says}");
        assert_eq!(serde_json::from_str::<Value>(&says)?["kind"], "invalid_argument");
    }
    Ok(())
}

#[test]
fn lock_export_supplies_a_clean_checkout() -> Result<()> {
    let project = repository("export")?;
    let root = project.path();
    assert_eq!(run(root, &["init"])?.0, Some(0));
    let ignore = read_to_string(root.join(".gitignore"))?;
    let spec = root.join(Spec::FILE);
    let lock = root.join(Lock::FILE);
    create_dir_all(root.join("src"))?;
    write(root.join("src/lib.rs"), "pub fn start() {}\n")?;
    write(&spec, "layer \"app\" \"src\" { describe std \"Library\" }\n")?;
    assert_eq!(run(root, &["lock"])?, (Some(0), "locked\n".to_owned()));
    assert!(root.join(arch::DATABASE).is_file());
    assert!(!lock.exists());
    let arch = arch::Arch::open(root, &download::Cache::locate()?)?;
    let approved = arch.locked()??;
    arch.save(&LegacyRecord("private history".into()))?;
    let (code, says) = run(&root.join("stopslop"), &["lock", "--export"])?;
    assert_eq!(code, Some(0), "{says}");
    assert_eq!(read_to_string(&lock)?, approved.to_string());
    assert_eq!(read_to_string(root.join(".gitignore"))?, ignore);

    let checkout = repository("checkout")?;
    let ci = checkout.path();
    create_dir_all(ci.join("stopslop"))?;
    create_dir_all(ci.join("src"))?;
    for name in ["src/lib.rs", Spec::FILE, Lock::FILE] {
        std::fs::copy(root.join(name), ci.join(name))?;
    }
    assert_eq!(run(ci, &["check"])?, (Some(0), WELL.to_owned()));
    assert!(!ci.join(arch::DATABASE).exists());
    write(ci.join(Spec::FILE), read_to_string(&spec)? + "// edited\n")?;
    let (code, says) = run(ci, &["check"])?;
    ensure!(code == Some(2) && says.contains("changed since it was locked"), "{says}");
    Ok(())
}

#[test]
fn lock_export_replaces_only_after_success() -> Result<()> {
    let project = repository("relock")?;
    let root = project.path();
    create_dir_all(root.join("stopslop"))?;
    let spec = root.join(Spec::FILE);
    let lock = root.join(Lock::FILE);
    write(&spec, "// original\n")?;
    assert_eq!(run(root, &["lock", "--export"])?.0, Some(0));
    let original = read_to_string(&lock)?;
    write(&spec, "undeclared\n")?;
    assert_eq!(run(root, &["lock", "--export"])?.0, Some(2));
    assert_eq!(read_to_string(&lock)?, original);
    let db = || arch::Arch::open(root, &download::Cache::locate()?)?.read::<Lock>();
    let prior = db()?;
    write(&spec, "// revised\n")?;
    let draft = lock.with_added_extension("tmp");
    write(&draft, "unrelated")?;
    assert_eq!(run(root, &["lock", "--update", "--export"])?.0, Some(2));
    assert_eq!(db()?, prior);
    assert_eq!(read_to_string(&lock)?, original);
    assert_eq!(read_to_string(&draft)?, "unrelated");
    std::fs::remove_file(draft)?;
    assert_eq!(run(root, &["lock"])?.0, Some(0));
    assert_eq!(read_to_string(&lock)?, original);
    assert_eq!(run(root, &["lock", "--update", "--export"])?.0, Some(0));
    let arch = arch::Arch::open(root, &download::Cache::locate()?)?;
    let revised = read_to_string(lock)?;
    assert_eq!(revised, arch.locked()??.to_string());
    assert_ne!(revised, original);
    Ok(())
}

#[cfg(unix)]
#[test]
fn lock_export_refuses_symlinks() -> Result<()> {
    let project = repository("linked-lock")?;
    let root = project.path();
    create_dir_all(root.join("stopslop"))?;
    write(root.join(Spec::FILE), "\n")?;
    assert_eq!(run(root, &["lock"])?.0, Some(0));
    let target = root.join("private");
    write(&target, "keep")?;
    let lock = root.join(Lock::FILE);
    std::os::unix::fs::symlink(&target, &lock)?;
    let (code, says) = run(root, &["lock", "--export"])?;
    ensure!(code == Some(2) && says.contains("symlink"), "{says}");
    assert!(lock.is_symlink());
    assert_eq!(read_to_string(target)?, "keep");
    Ok(())
}

#[test]
fn old_writes_cannot_change_cli_or_http_reports() -> Result<()> {
    let directory = made("history")?;
    let place = directory.path();
    run(place, &["fmt"])?;
    run(place, &["lock"])?;
    let check = || run(place, &["--json", "check"]);
    let baseline = check()?;
    assert_eq!(baseline.0, Some(1));
    let report: Value = serde_json::from_str(&baseline.1)?;
    let issue = &report["findings"][0];
    assert_eq!(issue["rule"], "uses");
    assert_eq!(report, json!({"findings": [issue], "excepted": [], "unasked": []}));

    let arch = arch::Arch::open(place, &download::Cache::locate()?)?;
    let row = LegacyRecord(format!(
        "problems {{\n    uses \"low/a.py\" {}\n    uses \"gone.py\" \"private history\"\n}}\n",
        issue["message"]
    ));
    arch.save(&row)?;
    assert_eq!(check()?, baseline);
    let server = Server::start(place)?;
    let api = server.api();
    let project = api.ask("GET", "architecture", &Value::Null, 200)?;
    assert_eq!(project["locked"], true);
    assert_eq!(project["spec"], arch.text());
    assert!(project.get("accepted").is_none());
    assert!(!project.to_string().contains("private history"));
    assert_eq!(server.get("/problems.json", None, 200)?, report);

    write(place.join("low/a.py"), "def a():\n    return 1\n")?;
    assert_eq!(run(place, &["check"])?, (Some(0), WELL.to_owned()));
    assert_eq!(server.get("/problems.json", None, 200)?["findings"], json!([]));
    assert_eq!(arch.read::<LegacyRecord>()?.context("lost old row")?.0, row.0);
    arch.save(&LegacyRecord("malformed {".to_owned()))?;
    assert_eq!(api.ask("GET", "architecture", &Value::Null, 200)?, project);
    assert_eq!(run(place, &["check"])?, (Some(0), WELL.to_owned()));
    Ok(())
}

#[test]
fn preview_revision_detects_a_same_length_edit_outside_the_excerpt() -> Result<()> {
    let directory = made("preview-revision")?;
    let place = directory.path();
    let file = place.join("low/a.py");
    let original = read_to_string(&file)?.replace('\n', "\r\n");
    write(&file, &original)?;
    run(place, &["fmt"])?;
    run(place, &["lock"])?;
    let server = Server::start(place)?;
    let api = server.api();
    let report = || server.get("/problems.json", None, 200);
    let request = json!({"code_expand":{"targets":["low/a.py:1"],"context":0}});
    let preview = || api.ask("POST", "selections", &request, 200);

    let checked = report()?;
    let issue = &checked["findings"][0];
    assert_eq!(issue["path"], "low/a.py");
    assert_eq!(issue["line"], 1);
    assert!(issue.get("source").is_none());
    let revision = issue["revision"].as_str().context("missing checked revision")?;
    assert_eq!(revision, graph::Revision::of(original.as_bytes()).to_string());
    let first = preview()?;
    let item = &first["files"][0]["items"][0];
    assert_eq!(item["source"], "from high.b import b");
    assert_eq!(item["revision"], revision);

    // A request can observe an edit even when the index still describes the previous bytes.
    let index = index::Index::open(place, &download::Cache::locate()?)?;
    let declarations = index.store().declarations();
    let original_id =
        declarations.get_named("low/a.py:a").context("missing original declaration")?.id;
    let query: index::Navigation = serde_json::from_value(request.clone())?;
    let edited = original.replace("def a", "def c");
    assert_eq!(edited.len(), original.len());
    write(file, &edited)?;
    let before_refresh = serde_json::to_value(query.answer(&index)?)?;
    let second = preview()?;
    assert_eq!(before_refresh, second);
    let live = &second["files"][0]["items"][0];
    assert_eq!(live["source"], item["source"]);
    assert_eq!(live["revision"], graph::Revision::of(edited.as_bytes()).to_string());
    assert_ne!(live["revision"], revision);
    assert_eq!(
        declarations.get_named("low/a.py:a").context("preview rebuilt the index")?.id,
        original_id
    );
    api.ask("POST", "selections", &json!({"code_outline":{"targets":["low/a.py"]}}), 200)?;
    let gone = declarations.get_named("low/a.py:a").err().context("stale declaration")?;
    assert_eq!(error::Error::from(gone).kind, error::Kind::NotFound);
    declarations.get_named("low/a.py:c")?;
    assert_eq!(report()?["findings"][0]["revision"], live["revision"]);
    Ok(())
}

#[test]
fn only_justified_exemptions_move_a_finding() -> Result<()> {
    let directory = made("exemptions")?;
    let place = directory.path();
    let source = place.join("low/a.py");
    let original = read_to_string(&source)?;
    let spec = place.join("stopslop/stopslop.spec");
    run(place, &["fmt"])?;
    run(place, &["lock"])?;
    let check = |status| -> Result<Value> {
        let (code, text) = run(place, &["--json", "check", "low"])?;
        assert_eq!(code, Some(status), "{text}");
        Ok(serde_json::from_str(&text)?)
    };
    write(&source, format!("# stopslop:allow uses\n{original}"))?;
    let invalid = check(1)?;
    assert_eq!(invalid["excepted"], json!([]));
    let findings = invalid["findings"].as_array().context("missing findings")?;
    for rule in ["allow", "uses"] {
        assert!(findings.iter().any(|f| f["rule"] == rule), "{invalid}");
    }
    write(&source, format!("# stopslop:allow uses -- temporary bridge\n{original}"))?;
    assert_eq!(check(0)?["excepted"][0]["rule"], "uses");

    write(&source, original)?;
    let text = read_to_string(&spec)?
        .replace("    uses\n", "    uses { except \"low/**\" reason=\"temporary bridge\" }\n");
    write(spec, text)?;
    run(place, &["fmt"])?;
    run(place, &["lock"])?;
    assert_eq!(check(0)?["excepted"][0]["rule"], "uses");
    Ok(())
}

#[test]
fn reports_firm_findings() -> Result<()> {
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
        ("stopslop/stopslop.spec", spec.as_str()),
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
    let (code, says) = run(place, &["--json", "check"])?;
    let found: Value = serde_json::from_str(&says)?;
    ensure!(code == Some(1) && found["findings"][0]["firm"] == true, "{says}");
    let (code, text) = run(place, &["check"])?;
    ensure!(code == Some(1) && text.contains("cannot suppress"), "{text}");
    let (code, help) = run(place, &["describe", "allow"])?;
    ensure!(code == Some(0) && help.contains("stopslop:allow-file"), "{help}");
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
    let path = place.join("stopslop/stopslop.spec");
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
    let path = place.join("stopslop/stopslop.spec");
    write(&path, read_to_string(&path)? + "layer \"all\" \"hi*\" { uses \"low\" }\n")?;
    write(place.join("low/a.py"), "")?;
    write(place.join("high/c.py"), "")?;
    run(place, &["fmt"])?;
    run(place, &["lock"])?;
    let (_, says) = run(place, &["check"])?;
    let wrong = "stopslop/stopslop.spec:13: `high` and `all` both have high/b.py and 1 more";
    assert!(says.starts_with(wrong) && says.contains("\n1 findings"), "{says}");
    Ok(())
}

/// A spec has one form: check says when it is in another, and fmt writes it so, as it was locked.
#[test]
fn writes_a_spec_in_its_form() -> Result<()> {
    let directory = made("formed")?;
    let place = directory.path();
    let path = place.join("stopslop/stopslop.spec");
    write(&path, read_to_string(&path)?.replace("    uses\n", "  uses\n"))?;
    run(place, &["lock"])?;
    let (code, says) = run(place, &["check"])?;
    assert!(
        code == Some(1) && says.contains("is not written as `stopslop fmt` writes it"),
        "{says}"
    );
    assert_eq!(run(place, &["fmt"])?, (Some(0), "written in its form, and locked\n".to_owned()));
    assert_eq!(run(place, &["fmt"])?, (Some(0), "it is written so already\n".to_owned()));
    let (_, says) = run(place, &["check"])?;
    assert!(!says.contains("stopslop fmt"), "{says}");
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
    let (_, raw) = run(place, &["--json", "describe", "uses"])?;
    let server = Server::start(place)?;
    let api = server.api();
    let description = api.ask("GET", "descriptions/uses", &Value::Null, 200)?;
    assert_eq!(serde_json::from_str::<Value>(&raw)?, json!([description]));
    assert_eq!(description["name"], "uses");
    assert!(description["about"].as_str().is_some_and(|text| !text.is_empty()));
    api.ask("GET", "descriptions/unknown-name", &Value::Null, 404)?;
    let (code, raw) = run(place, &["--json", "describe", "connect"])?;
    assert_eq!(code, Some(0), "{raw}");
    let glossary = serde_json::from_str::<Value>(&raw)?;
    assert_eq!(glossary[0]["name"], "connect");
    write(place.join(Spec::FILE), "rule connect \"missing.wasm\"\n")?;
    let (code, raw) = run(place, &["--json", "describe", "connect"])?;
    assert_eq!(code, Some(2), "{raw}");
    let failure = serde_json::from_str::<Value>(&raw)?;
    assert_eq!(failure["reason"], "unavailable_rule");
    let message = failure["message"].as_str().context("missing rule error")?;
    assert!(message.contains("connect") && message.contains("stopslop.spec:1"), "{raw}");
    assert_eq!(api.ask("GET", "descriptions/connect", &Value::Null, 422)?, failure);
    Ok(())
}

#[test]
fn a_directory_stands_for_its_files_only_where_it_has_no_other() -> Result<()> {
    let directory = made("folded")?;
    let place = directory.path();
    run(place, &["lock"])?;
    write(place.join("stopslop/notes.md"), "")?;
    write(place.join(LegacyRecord::FILE), "malformed {")?;
    create_dir_all(place.join("new"))?;
    write(place.join("new/a.py"), "")?;
    write(place.join("new/b.sql"), "")?;
    let (_, says) = run(place, &["gaps"])?;
    // The spec beside it is no gap, and yet it is in `stopslop/`: the directory does not stand for the note alone.
    assert!(says.contains("in no layer:\n  new/: 1 .py, 1 .sql\n  stopslop/notes.md\n"), "{says}");
    assert!(!says.contains(LegacyRecord::FILE), "{says}");
    Ok(())
}

fn serve_map(root: &Path) -> Result<(Server, Value)> {
    assert_eq!(run(root, &["fmt"])?.0, Some(0));
    assert_eq!(run(root, &["lock"])?.0, Some(0));
    let server = Server::start(root)?;
    let map = server.get("/map.json", None, 200)?;
    Ok((server, map))
}

fn file_index(map: &Value, path: &str) -> Result<usize> {
    let files = map["files"].as_array().context("missing map files")?;
    files.iter().position(|file| file["path"] == path).with_context(|| format!("missing {path}"))
}

#[test]
fn shows_it_as_a_page() -> Result<()> {
    let directory = made("shown")?;
    let (server, map) = serve_map(directory.path())?;
    assert_eq!(map["layers"], json!(["low", "high"]));
    let caller = file_index(&map, "low/a.py")?;
    let target = file_index(&map, "high/b.py")?;
    // One import and one call resolve to the same declaration.
    assert_eq!(map["ties"], serde_json::json!([[caller, target, 2, true]]));
    let denied = server.get("/map.json", Some("elsewhere.example"), 403)?;
    assert_eq!(denied["kind"], "permission_denied");
    Ok(())
}

#[test]
fn runtime_calls_rank_siblings_without_creating_imports() -> Result<()> {
    let directory = made("runtime")?;
    let root = directory.path();
    let spec = root.join(Spec::FILE);
    let links = [
        r#"connect "high/client.py" "high/workers/queue.py" via="http""#,
        r#"connect "high/workers/queue.py" "high/workers/job.py" via="rpc""#,
        r#"connect "high/workers/job.py" "high/workers/queue.py" via="rpc""#,
    ];
    write(&spec, format!("{}\n{}", links.join("\n"), read_to_string(&spec)?))?;
    create_dir_all(root.join("high/workers"))?;
    for path in ["high/client.py", "high/workers/queue.py", "high/workers/job.py"] {
        write(root.join(path), "def run():\n    pass\n")?;
    }
    let (_server, map) = serve_map(root)?;
    let layers = map["levels"].as_array().context("missing levels")?;
    let high = layers.iter().find(|l| l["name"] == "high").context("missing high")?;
    let parts = high["parts"].as_array().context("missing parts")?;
    let workers = parts.iter().position(|u| u["name"] == "workers").context("missing workers")?;
    let client = parts.iter().find(|u| u["name"] == "client.py").context("missing client")?;
    assert_eq!(client["uses"], json!([workers]));
    assert_eq!(client["rank"], 1);
    assert_eq!(parts[workers]["rank"], 0);
    let cycle = &parts[workers]["parts"];
    assert_eq!(cycle[0]["uses"], json!([1]));
    assert_eq!(cycle[1]["uses"], json!([0]));
    assert_eq!(cycle[0]["rank"], cycle[1]["rank"]);
    assert_eq!(map["ties"].as_array().context("missing imports")?.len(), 1);
    let caller = file_index(&map, "high/client.py")?;
    let queue = file_index(&map, "high/workers/queue.py")?;
    let saved = read_to_string(spec)?;
    let line = saved.lines().position(|line| line == links[0]).context("missing call")? + 1;
    let calls = map["connections"].as_array().context("missing runtime calls")?;
    assert_eq!(calls.len(), links.len());
    assert!(calls.contains(&json!({"from":caller,"to":queue,"via":"http","line":line})));

    std::fs::remove_file(root.join("high/workers/job.py"))?;
    let (status, issues) = run(root, &["--json", "check"])?;
    assert_eq!(status, Some(1));
    let found: Value = serde_json::from_str(&issues)?;
    let problems = found["findings"].as_array().context("missing findings")?;
    let missing: Vec<_> = problems.iter().filter(|f| f["rule"] == "connect").collect();
    assert_eq!(missing.len(), 2);
    assert!(missing.iter().all(|f| f["firm"] == true && f["line"] == f["spec"]));
    Ok(())
}

fn json_failure(args: &[&str]) -> Result<Value> {
    let output = Command::new(super::STOPSLOP).args(args).output()?;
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
        ["--json", "--private-example=value"],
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
    let missing = json_failure(&["--json", "ui", "--port"])?;
    ensure!(missing["message"] == "--port <PORT>: Expected a value", "{missing}");
    ensure!(missing["details"]["fields"][0]["message"] == "Expected a value");
    Ok(())
}

#[test]
fn clap_keeps_native_output() -> Result<()> {
    let program = super::STOPSLOP;
    for flag in ["--help", "--version"] {
        let output = Command::new(program).args(["--json", flag]).output()?;
        ensure!(output.status.success() && output.stderr.is_empty());
        ensure!(String::from_utf8(output.stdout)?.contains("stopslop"));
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
    let status = Command::new(super::STOPSLOP).arg("--help").stdout(writer).status()?;
    ensure!(status.code() == Some(2));
    Ok(())
}
