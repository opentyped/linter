//! The program, run on a repository of its own, that nothing describes.

use std::{
    fs::{create_dir_all, hard_link, read_dir, remove_dir_all, remove_file, rename, write},
    os::unix::fs::symlink,
    path::Path,
    process::{Command, Stdio},
};

use super::{background::Background, repository};
use anyhow::{Context as _, Result, ensure};
use download::Cache;
use git2::Repository;
use serde_json::{Value, json};
use tempfile::TempDir;

const BANK: &str = "def save(amount):
    \"\"\"Keeps what is left for later.\"\"\"
    return amount


class Bank:
    def pay(self):
        return save(1)
";

const SHOP: &str = "from bank import Bank


def sell(bank):
    made = Bank()
    return bank.pay()
";

const TEST: &str = "from shop import sell


def test_sell():
    assert sell(None)
";

/// A repository of its own with these files, indexed.
fn made(name: &str) -> Result<TempDir> {
    let directory = repository(name)?;
    let place = directory.path();
    for (path, text) in [("bank.py", BANK), ("shop.py", SHOP), ("test_shop.py", TEST)] {
        write(place.join(path), text)?;
    }
    workflow::Project::init(place)?;
    ask(place, &["files"])?;
    Ok(directory)
}

fn search() -> Command {
    let mut program = Command::new(super::STOPSLOP);
    program.arg("search");
    program
}

fn ask(place: &Path, words: &[&str]) -> Result<String> {
    let output = search().arg("-C").arg(place).args(words).output()?;
    ensure!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    Ok(String::from_utf8(output.stdout)?)
}

#[test]
fn show_reads_indexed_text_from_the_callers_directory() -> Result<()> {
    let project = repository("show-text")?;
    let root = project.path();
    let docs = root.join("docs");
    create_dir_all(&docs)?;
    write(docs.join("fee [1].md"), "First\r\n\r\nΔ fee")?;
    let whole: Value = serde_json::from_str(&ask(root, &["show", "docs/fee [1].md", "--json"])?)?;
    let last: Value = serde_json::from_str(&ask(&docs, &["show", "./fee [1].md:3", "--json"])?)?;
    assert_eq!(whole["code"], "1\tFirst\n2\t\n3\tΔ fee\n");
    assert_eq!(whole["start_line"], 1);
    assert_eq!(whole["end_line"], 3);
    assert_eq!(last["path"], "docs/fee [1].md");
    assert_eq!(last["at"], "docs/fee [1].md:3");
    assert_eq!(last["code"], "3\tΔ fee\n");
    assert_eq!(last["start_line"], 3);
    assert_eq!(last["end_line"], 3);
    assert!(last["source_revision"].is_string());
    assert_eq!(last["source_revision"], whole["source_revision"]);
    let blank = ask(&docs, &["show", "fee [1].md:2"])?;
    assert!(blank.contains("2\t\npath=docs/fee [1].md start_line=2 end_line=2\nsource_revision="));
    for suffix in ["0", "4", "4294967296", "unknown"] {
        assert!(ask(&docs, &["show", &format!("fee [1].md:{suffix}")]).is_err(), "{suffix}");
    }
    Ok(())
}

#[test]
fn show_refuses_unindexed_and_linked_text() -> Result<()> {
    let project = repository("show-links")?;
    let root = project.path();
    let outside = tempfile::tempdir()?;
    let private = outside.path().join("private.txt");
    write(&private, "private contents")?;
    write(root.join(".gitignore"), "hidden/\n")?;
    create_dir_all(root.join("hidden"))?;
    write(root.join("hidden/fee.txt"), "private contents")?;
    write(root.join("hidden/other.txt"), "private contents")?;
    write(root.join("fee.txt"), "safe contents")?;
    assert!(ask(root, &["show", "fee.txt:1"])?.contains("safe contents"));
    remove_file(root.join("fee.txt"))?;
    symlink(&private, root.join("fee.txt"))?;
    symlink(outside.path(), root.join("alias"))?;
    hard_link(root.join("hidden/other.txt"), root.join("hard.txt"))?;
    for target in [
        "fee.txt",
        "fee.txt:1",
        "alias/private.txt:1",
        "hard.txt",
        "hidden/fee.txt:1",
        ".git/HEAD",
        "../outside.txt",
        private.to_str().context("outside path")?,
        "hidden",
        ".",
    ] {
        let output = search().arg("-C").arg(root).args(["show", target, "--json"]).output()?;
        assert!(!output.status.success(), "{target}");
        assert!(output.stdout.is_empty(), "{target}");
        assert!(!String::from_utf8_lossy(&output.stderr).contains("private contents"));
    }
    Ok(())
}

#[test]
fn show_enforces_text_and_size_limits() -> Result<()> {
    let project = repository("show-bounds")?;
    let root = project.path();
    let mut bytes = vec![b'x'; 2 * 1024 * 1024];
    bytes[..3].copy_from_slice(b"ok\n");
    write(root.join("limit.txt"), &bytes)?;
    assert!(ask(root, &["show", "limit.txt:1"])?.contains("1\tok\n"));
    bytes.push(b'x');
    write(root.join("limit.txt"), bytes)?;
    write(root.join("binary.conf"), b"ok\n\0")?;
    write(root.join("invalid.txt"), b"ok\n\xff")?;
    write(root.join("empty.md"), "")?;
    for target in ["limit.txt:1", "binary.conf:1", "invalid.txt:1", "empty.md:1"] {
        let output = search().arg("-C").arg(root).args(["show", target, "--json"]).output()?;
        assert!(!output.status.success(), "{target}");
        let error: Value = serde_json::from_slice(&output.stderr)?;
        let kind = if target == "empty.md:1" { "not_found" } else { "failed_precondition" };
        assert_eq!(error["kind"], kind, "{target}: {error}");
    }
    Ok(())
}

#[test]
fn finds_methods_by_receiver_after_a_rename() -> Result<()> {
    let directory = repository("receivers")?;
    let place = directory.path();
    let source = r#"package inventory
type Item struct{}
type Order struct{}
func (i *Item) Label() string { return "item" }
func (o Order) Label() string { return "order" }
"#;
    let path = place.join("inventory.go");
    write(&path, source)?;
    for (receiver, text) in [("Item.Label", "item"), ("Order.Label", "order")] {
        let shown = ask(place, &["show", receiver])?;
        assert!(shown.contains(&format!("return \"{text}\"")), "{shown}");
    }
    write(path, source.replace("Item", "Product"))?;
    assert!(ask(place, &["show", "Product.Label"])?.contains("Product"));
    let old = search().arg("-C").arg(place).args(["show", "Item.Label"]).output()?;
    assert!(!old.status.success());
    Ok(())
}

#[test]
fn callers_preserve_the_use_line_and_select_the_right_accessor() -> Result<()> {
    let project = repository("caller-targets")?;
    let root = project.path();
    write(
        root.join("fees.js"),
        "function read() { return 1; } function write(v) {}\nclass C { get x() { return read(); } set x(v) { write(v); } }\n",
    )?;
    for (name, target) in [("read", "fees.js:C.x#1"), ("write", "fees.js:C.x#2")] {
        let callers: Value = serde_json::from_str(&ask(root, &["callers", name, "--json"])?)?;
        let shown: Value = serde_json::from_str(&ask(root, &["show", name, "--json"])?)?;
        assert_eq!(shown["used_by"], callers);
        assert_eq!(callers["sure"][0]["at"], "fees.js:2");
        assert_eq!(callers["sure"][0]["target"], target);
        assert!(callers.get("maybe").is_none());
        let caller: Value = serde_json::from_str(&ask(root, &["show", target, "--json"])?)?;
        assert_eq!(caller["uses"][0]["at"], format!("fees.js:{name}"));
        assert_eq!(
            ask(root, &["callers", name])?,
            format!("fees.js:2  method x  target={target}\n")
        );
    }
    Ok(())
}

#[test]
fn outline_targets_distinguish_impls_that_start_on_the_same_line() -> Result<()> {
    let project = repository("impl-targets")?;
    let root = project.path();
    write(
        root.join("lib.rs"),
        "struct A;\nimpl A { fn f(&self) {} } impl A { fn g(&self) {\n} }\n",
    )?;
    let outline: Vec<Value> = serde_json::from_str(&ask(root, &["outline", "lib.rs", "--json"])?)?;
    let blocks: Vec<_> = outline.iter().filter(|d| d["is"] == "impl A").collect();
    assert_eq!(blocks.len(), 2, "{outline:?}");
    for (block, end) in blocks.iter().zip([2, 3]) {
        let target = block["at"].as_str().context("missing impl selector")?;
        let shown: Value = serde_json::from_str(&ask(root, &["show", target, "--json"])?)?;
        assert_eq!(shown["is"], "impl A");
        assert_eq!(shown["start_line"], 2);
        assert_eq!(shown["end_line"], end);
    }
    assert!(ask(root, &["show", "lib.rs:A"])?.starts_with("lib.rs:1  struct A"));
    Ok(())
}

#[test]
fn receiver_change_replaces_the_call_edge() -> Result<()> {
    let directory = repository("receiver-edit")?;
    let place = directory.path();
    let file = place.join("lib.rs");
    let source = "struct Wallet;\nstruct Ticket;
impl Wallet { fn save(&self) {} }
impl Ticket { fn save(&self) {} }
fn pay(item: &Wallet) { item.save(); }
";
    write(&file, source)?;
    assert!(ask(place, &["callers", "lib.rs:3"])?.contains("function pay"));
    assert!(!ask(place, &["callers", "lib.rs:4"])?.contains("function pay"));
    // Same length, same method name. Only the declared receiver type changes.
    write(&file, source.replace("&Wallet", "&Ticket"))?;
    assert!(!ask(place, &["callers", "lib.rs:3"])?.contains("function pay"));
    assert!(ask(place, &["callers", "lib.rs:4"])?.contains("function pay"));
    assert!(ask(place, &["callees", "pay"])?.contains("lib.rs:4  method item.save"));
    Ok(())
}

#[test]
fn finds_what_is_asked_for() -> Result<()> {
    let directory = made("found")?;
    let place = directory.path();
    let save = "bank.py:1  pub function save(amount)\n";
    assert_eq!(ask(place, &["find", "save"])?, save);
    assert!(ask(place, &["about", "what is kept for later"])?.starts_with(save));
    assert_eq!(ask(place, &["outline", "bank.py"])?.lines().count(), 3);
    assert_eq!(ask(place, &["files"])?, ".stopslop/.gitignore\nbank.py\nshop.py\ntest_shop.py\n");
    assert!(ask(place, &["status"])?.contains("4 files, 1 of them tests"));
    let explored = ask(place, &["explore", "what is kept for later, and who pays"])?;
    for line in ["## bank.py", "3\t    return amount", "pay uses save at bank.py:8"] {
        assert!(explored.lines().any(|it| it == line), "no `{line}` in\n{explored}");
    }
    let json: Value = serde_json::from_str(&ask(place, &["--json", "find", "pay"])?)?;
    assert_eq!(json[0]["at"].as_str().context("no place")?, "bank.py:7");
    Ok(())
}

#[test]
fn says_what_a_change_goes_to() -> Result<()> {
    let directory = made("changed")?;
    let place = directory.path();
    assert_eq!(ask(place, &["callers", "save"])?, "bank.py:8  method pay  target=bank.py:7\n");
    // What a value is nobody says: that is told apart from what is known.
    let callers = "maybe, by the name alone:\nshop.py:6  function sell  target=shop.py:4\n";
    assert_eq!(ask(place, &["callers", "pay"])?, callers);
    let possible: Value = serde_json::from_str(&ask(place, &["callers", "pay", "--json"])?)?;
    assert_eq!(
        possible,
        json!({
            "sure": [],
            "maybe": [{"at": "shop.py:6", "target": "shop.py:4", "what": "function sell"}]
        })
    );
    assert_eq!(ask(place, &["callees", "pay"])?, "bank.py:1  function save\n");
    let impact = ask(place, &["impact", "Bank"])?;
    assert!(impact.starts_with("a change goes to "), "{impact}");
    let steps: Vec<&str> =
        impact.lines().map(|line| line.split("  pub").next().unwrap_or(line)).collect();
    assert!(steps.contains(&"1  shop.py:4") && steps.contains(&"2  test_shop.py:4"), "{impact}");
    assert_eq!(ask(place, &["affected", "shop.py"])?, "test_shop.py\n");
    let affected: Value = serde_json::from_str(&ask(place, &["affected", "shop.py", "--json"])?)?;
    assert_eq!(affected, json!({"sure": ["test_shop.py"], "maybe": []}));
    // A name that is written in a text may be meant; one that is in a comment is not.
    assert_eq!(ask(place, &["unused"])?, "nothing\n");
    let more = "\n\ndef lost():  # like kept\n    return 1\n\n\ndef kept():\n    return 1\n\n\nALL = \"lost\"\n";
    write(place.join("shop.py"), format!("{SHOP}{more}"))?;
    let unused = "shop.py:13  pub function kept()\nshop.py:17  pub variable ALL\n";
    assert_eq!(ask(place, &["unused", "shop.py"])?, unused);
    assert_eq!(ask(place, &["affected", "bank.py"])?, "test_shop.py\n");
    Ok(())
}

#[test]
fn follows_the_code() -> Result<()> {
    let directory = made("followed")?;
    let place = directory.path();
    let saved = Command::new(super::STOPSLOP)
        .arg("-C")
        .arg(place)
        .args([
            "annotations",
            "save",
            "--path",
            "bank.py",
            "--start-line",
            "1",
            "--end-line",
            "3",
            "--group",
            "math",
            "--note",
            "rounds down",
        ])
        .output()?;
    ensure!(saved.status.success(), "{}", String::from_utf8_lossy(&saved.stderr));
    let shown = ask(place, &["show", "save"])?;
    for line in [
        "annotation: math at 1–3: rounds down",
        "  bank.py:8  method pay  target=bank.py:7",
        "3\t    return amount",
    ] {
        assert!(shown.lines().any(|it| it == line), "no `{line}` in\n{shown}");
    }
    // Its code comes before what uses it, which may be more than there is room for.
    let (code, users) = (shown.find("3\t    return amount"), shown.find("used by:"));
    assert!(code.is_some() && code < users, "{shown}");
    // A moved selection has to be reviewed before it can guide another search.
    write(place.join("bank.py"), format!("import os\n\n\n{BANK}"))?;
    let shown = ask(place, &["show", "save"])?;
    assert!(shown.starts_with("bank.py:4") && !shown.contains("rounds down"), "{shown}");
    let files = ask(place, &["files"])?;
    assert!(files.contains(".stopslop/annotations/"), "{files}");
    assert!(!files.contains(".stopslop/local/"), "{files}");
    Ok(())
}

/// What nobody prepared is searched too, and nothing is written there; a repository in another is another.
#[test]
fn nothing_is_written_where_nobody_asked_for_it() -> Result<()> {
    let directory = made("outer")?;
    let place = directory.path();
    let inner = place.join("inner");
    create_dir_all(&inner)?;
    Repository::init(&inner)?;
    // Others call a directory so too.
    create_dir_all(inner.join("stopslop/arm"))?;
    write(inner.join("stopslop/arm/notes.txt"), "nothing to read")?;
    // Its own cache, for this test alone.
    let cache = place.join("cache");
    let ask = |words: &[&str]| -> Result<String> {
        let mut ask = search();
        let output =
            ask.env("XDG_CACHE_HOME", &cache).arg("-C").arg(&inner).args(words).output()?;
        Ok(String::from_utf8([output.stdout, output.stderr].concat())?)
    };
    assert_eq!(ask(&["files"])?, "stopslop/arm/notes.txt\n");
    assert!(ask(&["find", "save"])?.contains("nothing is called `save`"));
    assert_eq!(read_dir(inner.join("stopslop"))?.count(), 1);
    Ok(())
}

#[test]
fn watches_the_code() -> Result<()> {
    let directory = made("watched")?;
    let place = directory.path();
    let watch = Background::start(search().arg("-C").arg(place).arg("watch"))?;
    let first = watch.line()?;
    write(place.join("bank.py"), format!("import os\n{BANK}"))?;
    let second = watch.line()?;
    write(place.join("bank.py"), BANK)?;
    let third = watch.line()?;
    drop(watch);
    assert!(first.ends_with("is watched"), "{first}");
    assert!(second.contains("changed") && third.contains("changed"), "{second}\n{third}");
    Ok(())
}

// Opening Store directly reads only the watcher's committed state. A CLI query could repair it.
fn watched_state(place: &Path, path: &str, symbol: &str, linked: bool) -> Result<()> {
    let db = store::Store::open(&place.join(".stopslop/local/stopslop.db"))?;
    let files = db.files().find_under(&store::Directory::default())?;
    for candidate in ["bank.py", "vault.py"] {
        assert_eq!(files.iter().any(|f| f.path == candidate), candidate == path);
    }
    for name in ["amber", "cobalt"] {
        let matches = db.declarations().find_by_name(name, 9)?;
        let paths = matches.iter().map(|d| d.path.as_str()).collect::<Vec<_>>();
        assert_eq!(paths, if symbol == name { vec![path] } else { vec![] });
    }
    let buyer = db.declarations().get_named("buyer")?;
    let calls = db.references().find_by(&buyer)?;
    let targets = calls
        .iter()
        .filter_map(|r| match &r.target {
            store::reference::Target::Declaration(d) => Some((d.path.as_str(), d.name.as_str())),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(targets, if linked { vec![(path, "save")] } else { vec![] });
    Ok(())
}

#[test]
fn watch_tracks_changes_across_restart() -> Result<()> {
    let directory = repository("watch-lifecycle")?;
    let place = directory.path();
    let bank = place.join("bank.py");
    let vault = place.join("vault.py");
    let client = place.join("client.py");
    let source = "def save():\n    return 1\n\ndef amber():\n    pass\n";
    let caller = "from bank import save\n\ndef buyer():\n    return save()\n";
    write(&bank, source)?;
    write(&client, caller)?;
    workflow::Project::init(place)?;
    let doc = serde_json::json!({
        "id":"bank", "template":"note", "body":"Bank API", "files":["bank.py"]
    });
    assert!(!store::docs::save(place, serde_json::from_value(doc)?)?.summary.stale);

    let start = || -> Result<Background> {
        let watch = Background::start(search().arg("-C").arg(place).arg("watch"))?;
        let ready = watch.line()?;
        ensure!(ready.ends_with("is watched"), "{ready}");
        Ok(watch)
    };
    let watch = start()?;
    watched_state(place, "bank.py", "amber", true)?;
    write(&bank, source.replace("amber", "cobalt"))?;
    watch.line()?;
    watched_state(place, "bank.py", "cobalt", true)?;
    assert!(store::docs::Markdown::read(place, "bank")?.summary.stale);

    rename(&bank, &vault)?;
    watch.line()?;
    watched_state(place, "vault.py", "cobalt", false)?;
    write(&client, caller.replace("bank", "vault"))?;
    watch.line()?;
    watched_state(place, "vault.py", "cobalt", true)?;
    remove_file(&vault)?;
    watch.line()?;
    watched_state(place, "", "", false)?;
    drop(watch);

    // Startup must catch changes made while no watcher was listening.
    write(&vault, source)?;
    let _restarted = start()?;
    watched_state(place, "vault.py", "amber", true)?;
    assert!(store::docs::Markdown::read(place, "bank")?.summary.stale);
    Ok(())
}

/// Several agents ask at once, also when there is nothing yet: one reads the code, and all are answered.
#[test]
fn several_ask_at_once() -> Result<()> {
    let directory = made("several")?;
    let place = directory.path();
    for is_new in [true, false] {
        if is_new {
            write(place.join(".stopslop/local/stopslop.db"), "")?;
        } else {
            write(place.join("bank.py"), format!("import os\n{BANK}"))?;
        }
        let ask = || {
            let mut ask = search();
            let ask = ask.arg("-C").arg(place).args(["find", "save"]);
            ask.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()
        };
        let asked = (0..8).map(|_| ask()).collect::<Result<Vec<_>, _>>()?;
        for one in asked {
            let output = one.wait_with_output()?;
            ensure!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
            assert!(output.stdout.starts_with(b"bank.py:"));
        }
    }
    Ok(())
}

const TWO: &str = "class One:
    def run(self):
        return save(1) + save(2)


class Two:
    def run(self):
        return save(3)


def save(it):
    return it


def Über():
    return save(4)
";

#[test]
fn says_all_there_is_or_that_there_is_more() -> Result<()> {
    let directory = made("whole")?;
    let place = directory.path();
    write(place.join("two.py"), TWO.replace(" + save(2)", "\\\n            + save(2)"))?;
    // Every place, also of one that does it twice.
    let callers = "two.py:3  method run  target=two.py:2\n\
                   two.py:4  method run  target=two.py:2\n\
                   two.py:9  method run  target=two.py:8\n\
                   two.py:17  function Über  target=two.py:16\n";
    assert_eq!(ask(place, &["callers", "two.py:save"])?, callers);
    assert!(ask(place, &["find", "über"])?.starts_with("two.py:16"));
    assert!(ask(place, &["find", "run", "--max", "1"])?.ends_with("there are more\n"));
    assert!(!ask(place, &["find", "run", "--max", "2"])?.contains("there are more"));
    let first: Value =
        serde_json::from_str(&ask(place, &["find", "run", "--max", "1", "--json"])?)?;
    assert_eq!(
        first,
        json!({
            "places": [{"at": "two.py:2", "is": "pub method run()"}],
            "more": "these are the first 1: there are more"
        })
    );
    for (command, query) in [("about", "run"), ("like", "two.py:2")] {
        let result: Value =
            serde_json::from_str(&ask(place, &[command, query, "--max", "1", "--json"])?)?;
        assert_eq!(result["places"].as_array().map(Vec::len), Some(1), "{result}");
        assert!(result["more"].is_string());
    }
    for (command, query) in
        [("find", "run"), ("explore", "run"), ("about", "run"), ("like", "two.py:2")]
    {
        assert!(
            ask(place, &[command, query, "--max", "0"])
                .is_err_and(|e| e.to_string().contains("max"))
        );
    }
    // A file that is not there has no tests that are known, and no answer.
    assert!(ask(place, &["affected", "tow.py"]).is_err_and(|it| it.to_string().contains("tow.py")));
    Ok(())
}

/// A class of `lines` lines, with a method that keeps what is left.
fn class(name: &str, lines: usize) -> String {
    let head = format!(
        "class {name}:\n    \"\"\"Keeps what is left.\"\"\"\n\n    def keep(self):\n        \"\"\"Keeps what is left.\"\"\"\n"
    );
    head + &"        left = 1\n".repeat(lines - 5)
}

#[test]
fn gives_whole_what_is_under_sixty_lines() -> Result<()> {
    let directory = made("sized")?;
    let place = directory.path();
    write(place.join("short.py"), class("Short", 59))?;
    write(place.join("long.py"), class("Long", 60))?;
    let explored = ask(place, &["explore", "keeps what is left", "--max", "20"])?;
    let found = |line: &str| explored.lines().any(|it| it.starts_with(line));
    assert!(found("short.py:1  ") && found("long.py:1  ") && found("long.py:4  "), "{explored}");
    // What is longer is told by what in it was found.
    assert!(found("1\tclass Short:") && !found("1\tclass Long:"), "{explored}");
    Ok(())
}

/// The room for code is counted in characters: a function of 13 000, in twice as many bytes, has room.
#[test]
fn counts_the_room_in_characters() -> Result<()> {
    let directory = made("room")?;
    let place = directory.path();
    let line = format!("    left = \"{}\"\n", "ü".repeat(260));
    write(place.join("wide.py"), format!("def wide():\n{}", line.repeat(50)))?;
    let explored = ask(place, &["explore", "wide"])?;
    assert!(explored.lines().any(|it| it == "1\tdef wide():"), "{explored}");
    Ok(())
}

#[test]
fn current_annotations_follow_exact_source_ranges() -> Result<()> {
    let directory = made("kept")?;
    let place = directory.path();
    write(place.join("two.py"), TWO)?;
    let saved = Command::new(super::STOPSLOP)
        .arg("-C")
        .arg(place)
        .args([
            "annotations",
            "save",
            "--path",
            "two.py",
            "--start-line",
            "2",
            "--group",
            "test",
            "--note",
            "breaks",
        ])
        .output()?;
    ensure!(saved.status.success(), "{}", String::from_utf8_lossy(&saved.stderr));
    assert!(ask(place, &["show", "two.py:2"])?.contains("annotation: test at 2–2: breaks"));
    assert!(!ask(place, &["show", "two.py:7"])?.contains("breaks"));
    ask(place, &["note", "two.py:2", "breaks"]).unwrap_err();
    // Where it says that is, can be asked for, as any language writes it.
    for name in ["two.py:One.run", "One.run", "One::run", "two.py:One::run"] {
        assert!(ask(place, &["show", name])?.starts_with("two.py:2"), "{name}");
        assert!(ask(place, &["find", name])?.starts_with("two.py:2"), "{name}");
    }
    for name in ["run", "ne.run", "Three.run"] {
        assert!(ask(place, &["show", name]).is_err(), "{name}");
    }
    write(place.join("two.py"), TWO.replace("One", "Uno"))?;
    assert!(ask(place, &["show", "Uno.run"])?.contains("breaks"));
    write(place.join("two.py"), TWO.replace("run", "stop"))?;
    assert!(!ask(place, &["show", "One.stop"])?.contains("breaks"));
    Ok(())
}

fn isolated_cache(place: &Path) -> Result<std::path::PathBuf> {
    // A cache of its own, with what was downloaded.
    let cache = place.join(".git/cache");
    create_dir_all(cache.join("opentyped/stopslop"))?;
    let own = Cache::locate()?.directory().join("content-v2");
    symlink(own, cache.join("opentyped/stopslop/content-v2"))?;
    Ok(cache)
}

fn members(groups: &[Value]) -> impl Iterator<Item = &Value> {
    groups.iter().flat_map(|group| group["members"].as_array().into_iter().flatten())
}

fn origins<'a>(groups: &'a [Value], text: &str) -> Result<&'a [Value]> {
    let mut matches = members(groups).filter(|member| member["content"] == text);
    let member = matches.next().with_context(|| format!("missing {text}"))?;
    ensure!(matches.next().is_none(), "duplicate vector for {text}");
    Ok(member["sources"].as_array().context("missing sources")?)
}

fn check_persisted_origins(
    root: &Path,
    heading: &str,
    passage: &str,
    revision: &Value,
    note_revision: &str,
) -> Result<()> {
    use store::{ProjectAccess, embedding, open_existing_project};

    // Inspect the persisted snapshot before any query can populate missing origins.
    let db =
        open_existing_project(root, ProjectAccess::ReadOnly, std::time::Duration::from_secs(5))?
            .context("missing project index")?;
    let initial = serde_json::to_value(embedding::cluster(&db, 2)?)?;
    let groups = initial.as_array().context("missing clusters")?;
    let same_id = origins(groups, heading)?;
    assert_eq!(same_id.len(), 3);
    assert!(same_id.iter().any(|s| s["catalog_kind"] == "task" && s["origin"] == "builtin"));
    assert!(same_id.iter().any(|s| s["catalog_kind"] == "skill" && s["origin"] == "project"));
    let shared = origins(groups, passage)?;
    assert_eq!(shared.len(), 3);
    assert!(shared.iter().any(|s| s["kind"] == "document" && s["revision"] == *revision));
    assert!(shared.iter().any(|s| s["revision"] == note_revision
        && s["path"] == "bank.py"
        && s["start_line"] == 1
        && s["end_line"] == 1));
    Ok(())
}

#[test]
#[ignore = "requires the pinned model and Python parser already in the local cache"]
fn clusters_track_shared_passages_across_revisions_and_deletions() -> Result<()> {
    use store::{annotations, docs};
    use workflow::{Catalog, Definition, Project, Skill};

    ensure!(index::Embeddings::new().cached(&Cache::locate()?)?.is_some(), "model not installed");
    let directory = repository("cluster-origins")?;
    let root = directory.path();
    write(root.join("bank.py"), BANK)?;
    Project::init(root)?;
    let project = Project::open(root)?;
    let task = Catalog::builtin()?.tasks.first().context("missing bundled task")?;
    let id = &task.id;
    let heading = format!("{id} {}", task.description);
    let passage = "Keep the amber reserve for future withdrawals.";
    let body = format!("# {}\n\n{passage}", task.description);
    project.library().save(&Definition::Skill(Skill {
        id: id.clone(),
        title: None,
        description: None,
        tags: Vec::new(),
        body: body.clone(),
        preload: false,
    }))?;
    let doc = docs::save(
        root,
        serde_json::from_value(json!({
            "id": id, "template": "note", "body": body, "files": ["bank.py"]
        }))?,
    )?;
    let note = annotations::save(
        root,
        &serde_json::from_value(json!({
            "path": "bank.py", "start_line": 1, "group": "reserve", "note": passage
        }))?,
    )?;
    let cache = isolated_cache(root)?;
    let run = |words: &[&str]| -> Result<String> {
        let output =
            search().env("XDG_CACHE_HOME", &cache).arg("-C").arg(root).args(words).output()?;
        ensure!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        Ok(String::from_utf8(output.stdout)?)
    };
    run(&["init"])?;
    let revision = &serde_json::to_value(doc.summary)?["revision"];
    check_persisted_origins(root, &heading, passage, revision, &note.revision)?;

    let clusters = || -> Result<Vec<Value>> {
        let groups: Vec<Value> = serde_json::from_str(&run(&["clusters", "2", "--json"])?)?;
        assert_eq!(groups.len(), 2);
        for group in &groups {
            assert_eq!(group["size"], group["members"].as_array().context("members")?.len());
            assert_eq!(group["links"].as_array().context("links")?.len(), 1);
        }
        Ok(groups)
    };
    let current = clusters()?;
    assert_eq!(run(&["clusters", "2"])?.lines().count(), 2);
    let source: Value = serde_json::from_str(&run(&["show", "save", "--json"])?)?;
    assert!(
        members(&current)
            .flat_map(|m| m["sources"].as_array().into_iter().flatten())
            .any(|s| s["name"] == "save" && s["source_revision"] == source["source_revision"])
    );

    let path = root.join(format!(".stopslop/documents/{id}.md"));
    let updated = passage.replace("amber", "green");
    write(&path, std::fs::read_to_string(&path)?.replace(passage, &updated))?;
    remove_file(root.join("bank.py"))?;
    project.library().delete("skill", id)?;
    let changed = clusters()?;
    let live = docs::read(root, Some(id), None, None, None)?;
    let edited = origins(&changed, &updated)?;
    assert_eq!(edited.len(), 1);
    assert_eq!(edited[0]["revision"], live["revision"]);
    assert_ne!(edited[0]["revision"], *revision);
    let remaining = origins(&changed, passage)?;
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0]["stale"], true);
    let stale = annotations::Annotation::read(root, note.content.id)?;
    assert_eq!(remaining[0]["revision"], stale.revision);
    annotations::delete(root, note.content.id, &stale.revision)?;
    remove_file(path)?;
    run(&["init"])?;
    let last = clusters()?;
    assert_eq!(origins(&last, &heading)?.len(), 1);
    assert_eq!(origins(&last, &heading)?[0]["catalog_kind"], "task");
    assert!(!members(&last).any(|m| m["content"] == passage || m["content"] == updated));
    Ok(())
}

#[test]
fn repeated_init_preserves_annotations() -> Result<()> {
    let directory = repository("init-notes")?;
    let place = directory.path();
    write(place.join("bank.py"), BANK)?;
    let cache = isolated_cache(place)?;
    let run = |words: &[&str]| -> Result<String> {
        let output = Command::new(super::STOPSLOP)
            .env("XDG_CACHE_HOME", &cache)
            .arg("-C")
            .arg(place)
            .args(words)
            .output()?;
        ensure!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        Ok(String::from_utf8(output.stdout)?)
    };
    run(&["search", "show", "save"])?;
    assert!(!place.join(".stopslop").exists());
    run(&["init"])?;
    run(&[
        "annotations",
        "save",
        "--path",
        "bank.py",
        "--start-line",
        "1",
        "--group",
        "review",
        "--note",
        "updated locally",
    ])?;
    run(&["init"])?;
    assert!(run(&["annotations", "read"])?.contains("updated locally"));
    assert!(run(&["search", "show", "save"])?.contains("updated locally"));
    workflow::Project::open(place)?;
    Ok(())
}

#[test]
fn watched_cache_yields_to_project_index() -> Result<()> {
    let directory = made("moved")?;
    let place = directory.path();
    remove_dir_all(place.join(".stopslop"))?;
    let cache = isolated_cache(place)?;
    let run = |words: &[&str]| {
        let mut run = search();
        run.env("XDG_CACHE_HOME", &cache).arg("-C").arg(place).args(words).stdout(Stdio::piped());
        run
    };
    let watch = Background::start(&mut run(&["watch"]))?;
    watch.line()?;
    let cached = run(&["show", "save"]).output()?;
    assert!(cached.status.success());
    assert!(!place.join(".stopslop").exists());
    // Drafts outside private storage remain visible across the transition.
    for name in ["stopslop.spec.tmp", "stopslop.lock.tmp"] {
        let path = place.join(name);
        write(&path, "first")?;
        assert!(watch.line()?.contains("changed"), "{name}");
        write(&path, "edited in place")?;
        assert!(watch.line()?.contains("changed"), "{name}");
    }
    create_dir_all(place.join(".stopslop"))?;
    write(place.join(".stopslop/stopslop.spec"), "")?;
    assert!(watch.line()?.contains("changed"));
    let local = run(&["show", "save"]).output()?;
    drop(watch);
    assert!(local.status.success());
    assert_eq!(local.stdout, cached.stdout);
    assert!(place.join(".stopslop/local/stopslop.db").is_file());
    // It is no file of the code, also where Git was not told so.
    let files = String::from_utf8(run(&["files", ".stopslop"]).output()?.stdout)?;
    assert!(files.lines().any(|path| path == ".stopslop/stopslop.spec"), "{files}");
    assert!(!files.contains(".stopslop/local/"), "{files}");
    Ok(())
}

/// Something may write all the time, as a build does: what changes in the code is seen all the same.
#[test]
fn watches_while_others_write() -> Result<()> {
    let directory = made("busy")?;
    let place = directory.path();
    write(place.join(".gitignore"), "out\n")?;
    create_dir_all(place.join("out"))?;
    let watch = Background::start(search().arg("-C").arg(place).arg("watch"))?;
    watch.line()?;
    let mut other = Command::new("sh");
    let script = "i=0; while [ $i -lt 100 ]; do echo $i > out/a; i=$((i+1)); sleep 0.05; done";
    let mut other = Background::start(other.current_dir(place).args(["-c", script]))?;
    write(place.join("bank.py"), format!("import os\n{BANK}"))?;
    let said = watch.line()?;
    let is_busy = other.running()?;
    drop(other);
    drop(watch);
    assert!(is_busy && said.contains("changed"), "{said}");
    Ok(())
}

#[test]
fn outline_explains_how_to_start_a_working_tree() -> Result<()> {
    let project = TempDir::new()?;
    let place = project.path();
    write(place.join("bank.py"), BANK)?;
    let output = search().current_dir(place).args(["--json", "outline", "bank.py"]).output()?;
    assert!(!output.status.success());
    let failure: Value = serde_json::from_slice(&output.stderr)?;
    assert_eq!(failure["kind"], "failed_precondition");
    assert!(failure["message"].as_str().is_some_and(|message| message.contains("git init")));
    assert!(!place.join(".git").exists());

    Repository::init(place)?;
    assert!(ask(place, &["outline", "bank.py"])?.contains("save"));
    Ok(())
}

#[test]
fn bare_repository_needs_a_checkout() -> Result<()> {
    let project = TempDir::new()?;
    Repository::init_bare(project.path())?;
    let output = search().current_dir(project.path()).args(["--json", "outline", "."]).output()?;
    assert!(!output.status.success());
    let failure: Value = serde_json::from_slice(&output.stderr)?;
    assert_eq!(failure["kind"], "failed_precondition");
    assert!(failure["message"].as_str().is_some_and(|message| message.contains("checkout")));
    Ok(())
}

#[test]
fn broken_worktree_link_does_not_suggest_initializing_again() -> Result<()> {
    let project = TempDir::new()?;
    write(project.path().join(".git"), "gitdir: missing\n")?;
    let output = search().current_dir(project.path()).args(["--json", "outline", "."]).output()?;
    assert!(!output.status.success());
    let failure: Value = serde_json::from_slice(&output.stderr)?;
    assert_eq!(failure["kind"], "failed_precondition");
    let message = failure["message"].as_str().context("missing message")?;
    assert!(message.contains(".git") && !message.contains("git init"));
    Ok(())
}

#[test]
fn project_commands_reject_invalid_directories_consistently() -> Result<()> {
    let project = repository("search-root")?;
    write(project.path().join("private.ts"), "export function main() {}")?;
    for (path, kind) in [
        ("private-missing", "not_found"),
        ("private.ts", "invalid_argument"),
        ("private.ts/child", "invalid_argument"),
    ] {
        let mut expected = None;
        for command in
            [&["search", "outline", "main.ts"][..], &["init"], &["check"], &["workflow", "list"]]
        {
            let output = Command::new(super::STOPSLOP)
                .current_dir(project.path())
                .args(["--json", "-C", path])
                .args(command)
                .output()?;
            assert!(!output.status.success(), "{path}");
            let failure: Value = serde_json::from_slice(&output.stderr)?;
            assert_eq!(failure["kind"], kind, "{command:?}: {failure}");
            let message = failure["message"].as_str().context("missing message")?;
            assert!(message.contains("directory") && !message.contains("private"), "{message}");
            assert_eq!(expected.get_or_insert_with(|| failure.clone()), &failure);
        }
    }
    assert!(!project.path().join(".stopslop").exists());
    Ok(())
}

fn replace_storage(root: &Path) -> Result<()> {
    // Prepare the database elsewhere so the watcher sees only the directory swap.
    let fresh = repository("fresh-index")?;
    workflow::Project::init(fresh.path())?;
    rename(root.join(".stopslop/local"), root.join(".git/previous"))?;
    rename(fresh.path().join(".stopslop/local"), root.join(".stopslop/local"))?;
    Ok(())
}

fn stored_symbol(directory: &Path, expected: &str, absent: &str) -> Result<()> {
    let store = store::Store::open(&directory.join("stopslop.db"))?;
    assert_eq!(store.declarations().get_named(expected)?.path, "bank.py");
    assert!(store.declarations().find_by_name(absent, 1)?.is_empty());
    Ok(())
}

#[test]
fn reused_index_writes_only_the_current_database() -> Result<()> {
    use index::Index;
    use std::sync::Arc;
    let project = repository("replace-index")?;
    let root = project.path();
    workflow::Project::init(root)?;
    write(root.join("bank.py"), "def before(): pass")?;
    let cache = Cache::locate()?;
    let first = Arc::new(Index::open(root, &cache)?);
    workflow::Project::init(root)?;
    let (same, published) = Index::open_or_refresh(root, &cache, Some(Arc::clone(&first)))?;
    assert!(!published);
    assert!(Arc::ptr_eq(&first, &same));
    replace_storage(root)?;
    let stale = first.refresh().err().context("a moved database must reject refresh")?;
    assert_eq!(stale.downcast_ref::<error::Error>().map(|e| e.kind), Some(error::Kind::Aborted));
    drop(first);
    let (next, published) = Index::open_or_refresh(root, &cache, Some(same))?;
    assert!(published);
    stored_symbol(&root.join(".stopslop/local"), "before", "after")?;
    write(root.join("bank.py"), "def after(): pass")?;
    next.refresh()?;
    stored_symbol(&root.join(".stopslop/local"), "after", "before")?;
    stored_symbol(&root.join(".git/previous"), "before", "after")
}

#[test]
fn watch_tracks_git_membership_without_touching_source() -> Result<()> {
    let project = repository("watch-membership")?;
    let root = project.path();
    workflow::Project::init(root)?;
    write(root.join("bank.py"), "def deposit(): pass")?;
    write(root.join("extra.py"), "def withdrawal(): pass")?;
    let watch = Background::start(search().arg("-C").arg(root).arg("watch"))?;
    assert!(watch.line()?.ends_with("is watched"));
    let state = root.join(".stopslop/local");
    write(root.join(".git/info/exclude"), "extra.py\n")?;
    assert!(watch.line()?.contains("changed"));
    stored_symbol(&state, "deposit", "withdrawal")?;

    // Git keeps listing an ignored file once it is tracked.
    let repository = Repository::open(root)?;
    let mut index = repository.index()?;
    index.add_path(Path::new("extra.py"))?;
    index.write()?;
    assert!(watch.line()?.contains("changed"));
    let store = store::Store::open(&state.join("stopslop.db"))?;
    assert_eq!(store.declarations().get_named("withdrawal")?.path, "extra.py");
    Ok(())
}

#[test]
fn watch_switches_to_the_replacement_database() -> Result<()> {
    let project = repository("replace-watch")?;
    let root = project.path();
    workflow::Project::init(root)?;
    write(root.join("bank.py"), "def before(): pass")?;
    let watch = Background::start(search().arg("-C").arg(root).arg("watch"))?;
    assert!(watch.line()?.ends_with("is watched"));
    replace_storage(root)?;
    assert!(watch.line()?.contains("changed"));
    stored_symbol(&root.join(".stopslop/local"), "before", "after")?;
    write(root.join("bank.py"), "def after(): pass")?;
    assert!(watch.line()?.contains("changed"));
    stored_symbol(&root.join(".stopslop/local"), "after", "before")?;
    stored_symbol(&root.join(".git/previous"), "before", "after")
}

#[test]
fn cached_index_rejects_refresh_after_project_init() -> Result<()> {
    let project = repository("retire-cache")?;
    let root = project.path();
    write(root.join("bank.py"), "def before(): pass")?;
    let cache = Cache::locate()?;
    let cached = index::Index::open(root, &cache)?;
    assert!(!root.join(".stopslop/local").exists());
    workflow::Project::init(root)?;
    write(root.join("bank.py"), "def after(): pass")?;
    let retired = cached.refresh().err().context("the project now owns the index")?;
    assert_eq!(error::Error::from(retired).kind, error::Kind::Aborted);
    let active = index::Index::open(root, &cache)?;
    assert!(!active.refresh()?);
    stored_symbol(&root.join(".stopslop/local"), "after", "before")
}

#[test]
fn watch_adopts_project_storage_after_init() -> Result<()> {
    let project = repository("init-watch")?;
    let root = project.path();
    write(root.join("bank.py"), "def before(): pass")?;
    let watch = Background::start(
        search().env("XDG_CACHE_HOME", isolated_cache(root)?).arg("-C").arg(root).arg("watch"),
    )?;
    assert!(watch.line()?.ends_with("is watched"));
    assert!(!root.join(".stopslop/local").exists());
    workflow::Project::init(root)?;
    assert!(watch.line()?.contains("changed"));
    stored_symbol(&root.join(".stopslop/local"), "before", "after")
}
