//! The program, run on a repository of its own, that nothing describes.

use std::{
    fs::{create_dir_all, read_dir, remove_dir_all, remove_file, rename, write},
    os::unix::fs::symlink,
    path::Path,
    process::{Command, Stdio},
};

use super::{background::Background, repository};
use anyhow::{Context as _, Result, ensure};
use download::Cache;
use git2::Repository;
use serde_json::Value;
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
    ask(place, &["init"])?;
    Ok(directory)
}

fn search() -> Command {
    let mut program = Command::new(super::LINTER);
    program.arg("search");
    program
}

fn ask(place: &Path, words: &[&str]) -> Result<String> {
    let output = search().arg("-C").arg(place).args(words).output()?;
    ensure!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    Ok(String::from_utf8(output.stdout)?)
}

#[test]
fn finds_what_is_asked_for() -> Result<()> {
    let directory = made("found")?;
    let place = directory.path();
    let save = "bank.py:1  pub function save(amount)\n";
    assert_eq!(ask(place, &["find", "save"])?, save);
    assert!(ask(place, &["about", "what is kept for later"])?.starts_with(save));
    assert_eq!(ask(place, &["outline", "bank.py"])?.lines().count(), 3);
    assert_eq!(ask(place, &["files"])?, "bank.py\nshop.py\ntest_shop.py\n");
    assert!(ask(place, &["status"])?.contains("3 files, 1 of them tests"));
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
    assert_eq!(ask(place, &["callers", "save"])?, "bank.py:8  method pay\n");
    // What a value is nobody says: that is told apart from what is known.
    let callers = "maybe, by the name alone:\nshop.py:6  function sell\n";
    assert_eq!(ask(place, &["callers", "pay"])?, callers);
    assert_eq!(ask(place, &["callees", "pay"])?, "bank.py:1  function save\n");
    let impact = ask(place, &["impact", "Bank"])?;
    assert!(impact.starts_with("a change goes to "), "{impact}");
    let steps: Vec<&str> =
        impact.lines().map(|line| line.split("  pub").next().unwrap_or(line)).collect();
    assert!(steps.contains(&"1  shop.py:4") && steps.contains(&"2  test_shop.py:4"), "{impact}");
    assert_eq!(ask(place, &["affected", "shop.py"])?, "test_shop.py\n");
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
    ask(place, &["note", "save", "rounds down", "--by", "ada"])?;
    let shown = ask(place, &["show", "save"])?;
    for line in
        ["note: ada on save: rounds down", "  bank.py:8  method pay", "3\t    return amount"]
    {
        assert!(shown.lines().any(|it| it == line), "no `{line}` in\n{shown}");
    }
    // Its code comes before what uses it, which may be more than there is room for.
    let (code, users) = (shown.find("3\t    return amount"), shown.find("used by:"));
    assert!(code.is_some() && code < users, "{shown}");
    // What changed is seen, and what was noted stays.
    write(place.join("bank.py"), format!("import os\n\n\n{BANK}"))?;
    let shown = ask(place, &["show", "save"])?;
    assert!(shown.starts_with("bank.py:4") && shown.contains("rounds down"), "{shown}");
    // Neither the database nor its generated ignore file belongs in search results.
    let kept =
        read_dir(place.join("arch"))?.map(|it| Ok(it?.file_name())).collect::<Result<Vec<_>>>()?;
    assert_eq!(kept.len(), 2, "{kept:?}");
    assert!(!ask(place, &["files"])?.contains("arch/"));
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
    create_dir_all(inner.join("arch/arm"))?;
    write(inner.join("arch/arm/notes.txt"), "nothing to read")?;
    // Its own cache, for this test alone.
    let cache = place.join("cache");
    let ask = |words: &[&str]| -> Result<String> {
        let mut ask = search();
        let output =
            ask.env("XDG_CACHE_HOME", &cache).arg("-C").arg(&inner).args(words).output()?;
        Ok(String::from_utf8([output.stdout, output.stderr].concat())?)
    };
    assert_eq!(ask(&["files"])?, "arch/arm/notes.txt\n");
    assert!(ask(&["find", "save"])?.contains("nothing is called `save`"));
    assert_eq!(read_dir(inner.join("arch"))?.count(), 1);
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
    let db = store::Store::open(&place.join("arch/arch.db"))?;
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
    workflow::Project::seed(place)?;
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
            write(place.join("arch/arch.db"), "")?;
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
    let callers = "two.py:3  method run\ntwo.py:4  method run\ntwo.py:9  method run\ntwo.py:17  function Über\n";
    assert_eq!(ask(place, &["callers", "two.py:save"])?, callers);
    assert!(ask(place, &["find", "über"])?.starts_with("two.py:16"));
    assert!(ask(place, &["find", "run", "--max", "1"])?.ends_with("there are more\n"));
    assert!(!ask(place, &["find", "run", "--max", "2"])?.contains("there are more"));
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
fn a_note_is_of_one_thing_and_stays() -> Result<()> {
    let directory = made("kept")?;
    let place = directory.path();
    write(place.join("two.py"), TWO)?;
    ask(place, &["note", "two.py:2", "breaks"])?;
    assert!(ask(place, &["show", "two.py:2"])?.contains("note: me on One.run: breaks"));
    assert!(!ask(place, &["show", "two.py:7"])?.contains("breaks"));
    assert_eq!(ask(place, &["notes"])?, "two.py:One.run\n  me: breaks\n");
    // Where it says that is, can be asked for, as any language writes it.
    for name in ["two.py:One.run", "One.run", "One::run", "two.py:One::run"] {
        assert!(ask(place, &["show", name])?.starts_with("two.py:2"), "{name}");
        assert!(ask(place, &["find", name])?.starts_with("two.py:2"), "{name}");
    }
    for name in ["run", "ne.run", "Three.run"] {
        assert!(ask(place, &["show", name]).is_err(), "{name}");
    }
    write(place.join("two.py"), TWO.replace("One", "Uno"))?;
    assert_eq!(ask(place, &["notes"])?, "two.py:One.run (it is there no more)\n  me: breaks\n");
    Ok(())
}

fn isolated_cache(place: &Path) -> Result<std::path::PathBuf> {
    // A cache of its own, with what was downloaded.
    let cache = place.join(".git/cache");
    create_dir_all(cache.join("opentyped/linter"))?;
    let own = Cache::locate()?.directory().join("content-v2");
    symlink(own, cache.join("opentyped/linter/content-v2"))?;
    Ok(cache)
}

#[test]
fn project_init_preserves_cached_notes_once() -> Result<()> {
    let directory = repository("init-notes")?;
    let place = directory.path();
    write(place.join("bank.py"), BANK)?;
    let cache = isolated_cache(place)?;
    let run = |words: &[&str]| -> Result<String> {
        let output = Command::new(super::LINTER)
            .env("XDG_CACHE_HOME", &cache)
            .arg("-C")
            .arg(place)
            .args(words)
            .output()?;
        ensure!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        Ok(String::from_utf8(output.stdout)?)
    };
    run(&["search", "note", "save", "before init"])?;
    assert!(!place.join("arch").exists());
    run(&["init"])?;
    run(&["seed"])?;
    assert_eq!(run(&["search", "notes"])?, "bank.py:save\n  me: before init\n");
    run(&["search", "note", "save", "updated locally"])?;
    run(&["init"])?;
    assert_eq!(run(&["search", "notes"])?, "bank.py:save\n  me: updated locally\n");
    workflow::Project::open(place)?;
    Ok(())
}

#[test]
fn what_is_noted_comes_along() -> Result<()> {
    let directory = made("moved")?;
    let place = directory.path();
    remove_dir_all(place.join("arch"))?;
    let cache = isolated_cache(place)?;
    let run = |words: &[&str]| {
        let mut run = search();
        run.env("XDG_CACHE_HOME", &cache).arg("-C").arg(place).args(words).stdout(Stdio::piped());
        run
    };
    let watch = Background::start(&mut run(&["watch"]))?;
    watch.line()?;
    run(&["note", "save", "rounds down"]).status()?;
    assert!(!place.join("arch").exists());
    create_dir_all(place.join("arch"))?;
    write(place.join("arch/arch.spec"), "")?;
    write(place.join("arch/.gitignore"), "# nothing of ours\n")?;
    let notes = run(&["notes"]).output();
    drop(watch);
    assert_eq!(String::from_utf8(notes?.stdout)?, "bank.py:save\n  me: rounds down\n");
    assert!(place.join("arch/arch.db").is_file());
    // It is no file of the code, also where Git was not told so.
    let files = String::from_utf8(run(&["files", "arch"]).output()?.stdout)?;
    assert_eq!(files, "arch/.gitignore\narch/arch.spec\n");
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
        for command in [&["search", "outline", "main.ts"][..], &["init"], &["check"], &["seed"]] {
            let output = Command::new(super::LINTER)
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
    assert!(!project.path().join("arch").exists());
    Ok(())
}

fn replace_storage(root: &Path) -> Result<()> {
    rename(root.join("arch"), root.join(".git/previous"))?;
    workflow::Project::init(root)?;
    Ok(())
}

fn stored_symbol(directory: &Path, expected: &str, absent: &str) -> Result<()> {
    let store = store::Store::open(&directory.join("arch.db"))?;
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
    workflow::Project::seed(root)?;
    let (same, published) = Index::open_or_refresh(root, &cache, Some(Arc::clone(&first)))?;
    assert!(!published);
    assert!(Arc::ptr_eq(&first, &same));
    replace_storage(root)?;
    let stale = first.refresh().err().context("a moved database must reject refresh")?;
    assert_eq!(stale.downcast_ref::<error::Error>().map(|e| e.kind), Some(error::Kind::Aborted));
    drop(first);
    let (next, published) = Index::open_or_refresh(root, &cache, Some(same))?;
    assert!(published);
    stored_symbol(&root.join("arch"), "before", "after")?;
    write(root.join("bank.py"), "def after(): pass")?;
    next.refresh()?;
    stored_symbol(&root.join("arch"), "after", "before")?;
    stored_symbol(&root.join(".git/previous"), "before", "after")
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
    stored_symbol(&root.join("arch"), "before", "after")?;
    write(root.join("bank.py"), "def after(): pass")?;
    assert!(watch.line()?.contains("changed"));
    stored_symbol(&root.join("arch"), "after", "before")?;
    stored_symbol(&root.join(".git/previous"), "before", "after")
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
    assert!(!root.join("arch").exists());
    workflow::Project::init(root)?;
    assert!(watch.line()?.contains("changed"));
    stored_symbol(&root.join("arch"), "before", "after")
}
