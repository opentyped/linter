//! The program, run on a repository of its own, that nothing describes.

use std::{
    fs::{create_dir_all, read_dir, remove_dir_all, write},
    io::{BufRead as _, BufReader},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

use anyhow::{Context as _, Result, ensure};
use git2::Repository;
use serde_json::Value;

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
fn made(name: &str) -> Result<PathBuf> {
    let place = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if place.exists() {
        remove_dir_all(&place)?;
    }
    create_dir_all(&place)?;
    Repository::init(&place)?;
    for (path, text) in [("bank.py", BANK), ("shop.py", SHOP), ("test_shop.py", TEST)] {
        write(place.join(path), text)?;
    }
    ask(&place, &["init"])?;
    Ok(place)
}

fn ask(place: &Path, words: &[&str]) -> Result<String> {
    let output =
        Command::new(env!("CARGO_BIN_EXE_search")).arg("-C").arg(place).args(words).output()?;
    ensure!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    Ok(String::from_utf8(output.stdout)?)
}

#[test]
fn finds_what_is_asked_for() -> Result<()> {
    let place = made("found")?;
    let save = "bank.py:1  pub function save(amount)\n";
    assert_eq!(ask(&place, &["find", "save"])?, save);
    assert!(ask(&place, &["about", "what is kept for later"])?.starts_with(save));
    assert_eq!(ask(&place, &["outline", "bank.py"])?.lines().count(), 3);
    assert_eq!(ask(&place, &["files"])?, "arch/.gitignore\nbank.py\nshop.py\ntest_shop.py\n");
    assert!(ask(&place, &["status"])?.contains("4 files, 1 of them tests"));
    let explored = ask(&place, &["explore", "what is kept for later, and who pays"])?;
    for line in ["## bank.py", "3\t    return amount", "pay uses save at bank.py:8"] {
        assert!(explored.lines().any(|it| it == line), "no `{line}` in\n{explored}");
    }
    let json: Value = serde_json::from_str(&ask(&place, &["--json", "find", "pay"])?)?;
    assert_eq!(json[0]["at"].as_str().context("no place")?, "bank.py:7");
    Ok(())
}

#[test]
fn says_what_a_change_goes_to() -> Result<()> {
    let place = made("changed")?;
    assert_eq!(ask(&place, &["callers", "save"])?, "bank.py:8  method pay\n");
    // What a value is nobody says: that is told apart from what is known.
    let callers = "maybe, by the name alone:\nshop.py:6  function sell\n";
    assert_eq!(ask(&place, &["callers", "pay"])?, callers);
    assert_eq!(ask(&place, &["callees", "pay"])?, "bank.py:1  function save\n");
    let impact = ask(&place, &["impact", "Bank"])?;
    let steps: Vec<&str> =
        impact.lines().map(|line| line.split("  pub").next().unwrap_or(line)).collect();
    assert!(steps.contains(&"1  shop.py:4") && steps.contains(&"2  test_shop.py:4"), "{impact}");
    assert_eq!(ask(&place, &["affected", "shop.py"])?, "test_shop.py\n");
    // A name that is written in a text may be meant; one that is in a comment is not.
    assert_eq!(ask(&place, &["unused"])?, "nothing\n");
    let more = "\n\ndef lost():  # like kept\n    return 1\n\n\ndef kept():\n    return 1\n\n\nALL = \"lost\"\n";
    write(place.join("shop.py"), format!("{SHOP}{more}"))?;
    let unused = "shop.py:13  pub function kept()\nshop.py:17  pub variable ALL\n";
    assert_eq!(ask(&place, &["unused", "shop.py"])?, unused);
    assert_eq!(ask(&place, &["affected", "bank.py"])?, "test_shop.py\n");
    Ok(())
}

#[test]
fn follows_the_code() -> Result<()> {
    let place = made("followed")?;
    ask(&place, &["note", "save", "rounds down", "--by", "ada"])?;
    let shown = ask(&place, &["show", "save"])?;
    for line in
        ["note: ada on save: rounds down", "  bank.py:8  method pay", "3\t    return amount"]
    {
        assert!(shown.lines().any(|it| it == line), "no `{line}` in\n{shown}");
    }
    // What changed is seen, and what was noted stays.
    write(place.join("bank.py"), format!("import os\n\n\n{BANK}"))?;
    let shown = ask(&place, &["show", "save"])?;
    assert!(shown.starts_with("bank.py:4") && shown.contains("rounds down"), "{shown}");
    // It leaves one file, that Git does not see.
    let kept =
        read_dir(place.join("arch"))?.map(|it| Ok(it?.file_name())).collect::<Result<Vec<_>>>()?;
    assert_eq!(kept.len(), 2, "{kept:?}");
    assert!(ask(&place, &["files"])?.contains("arch/.gitignore"));
    Ok(())
}

/// What nobody prepared is searched too, and nothing is written there; a repository in another is another.
#[test]
fn nothing_is_written_where_nobody_asked_for_it() -> Result<()> {
    let place = made("outer")?;
    let inner = place.join("inner");
    create_dir_all(&inner)?;
    Repository::init(&inner)?;
    // Others call a directory so too.
    create_dir_all(inner.join("arch/arm"))?;
    write(inner.join("arch/arm/notes.txt"), "nothing to read")?;
    // Its own cache, for this test alone.
    let cache = place.join("cache");
    let ask = |words: &[&str]| -> Result<String> {
        let mut ask = Command::new(env!("CARGO_BIN_EXE_search"));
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
    let place = made("watched")?;
    let mut watch = Command::new(env!("CARGO_BIN_EXE_search"));
    let mut watch = watch.arg("-C").arg(&place).arg("watch").stdout(Stdio::piped()).spawn()?;
    let mut says = BufReader::new(watch.stdout.take().context("it says nothing")?).lines();
    let first = says.next().context("it ended")??;
    write(place.join("bank.py"), format!("import os\n{BANK}"))?;
    let second = says.next().context("it ended")??;
    watch.kill()?;
    watch.wait()?;
    assert!(first.ends_with("is watched") && second.contains("changed"), "{first}\n{second}");
    Ok(())
}

/// Several agents ask at once, also when there is nothing yet: one reads the code, and all are answered.
#[test]
fn several_ask_at_once() -> Result<()> {
    let place = made("several")?;
    for is_new in [true, false] {
        if is_new {
            write(place.join("arch/arch.db"), "")?;
        } else {
            write(place.join("bank.py"), format!("import os\n{BANK}"))?;
        }
        let ask = || {
            let mut ask = Command::new(env!("CARGO_BIN_EXE_search"));
            let ask = ask.arg("-C").arg(&place).args(["find", "save"]);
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
