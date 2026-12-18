//! The program, run on a repository of its own: it says how agents of an agent's own are to judge it.

use std::{
    fs::{create_dir_all, remove_dir_all, write},
    path::{Path, PathBuf},
    process::Command,
};

use anyhow::{Context as _, Result};
use git2::Repository;
use index::Index;
use source::Cache;
use store::{Note, note};

fn made(name: &str) -> Result<PathBuf> {
    let place = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if place.exists() {
        remove_dir_all(&place)?;
    }
    create_dir_all(place.join("arch"))?;
    Repository::init(&place)?;
    for (path, text) in [
        ("bank/a.py", "def save(amount):\n    return amount\n\n\ndef pay():\n    return save(1)\n"),
        ("shop/b.py", "def sell():\n    return 1\n"),
    ] {
        let path = place.join(path);
        create_dir_all(path.parent().context("no directory")?)?;
        write(path, text)?;
    }
    // A place for an index.
    write(place.join("arch/arch.db"), "")?;
    Ok(place)
}

fn run(place: &Path, words: &[&str]) -> Result<(Option<i32>, String)> {
    let mut program = Command::new(env!("CARGO_BIN_EXE_architect"));
    let output = program.arg("-C").arg(place).args(words).output()?;
    let says = [output.stdout, output.stderr].concat();
    Ok((output.status.code(), String::from_utf8(says)?))
}

/// Who changes something comes first, one after another; who says what is wrong looks at a part each, all at
/// once; who sums that up comes last.
#[test]
fn says_who_works_when() -> Result<()> {
    let place = made("plan")?;
    let (code, plan) = run(&place, &["plan"])?;
    assert_eq!(code, Some(0), "{plan}");
    let at = |text: &str| plan.find(text).with_context(|| format!("no `{text}` in\n{plan}"));
    assert!(at("1. `scope` (to do)")? < at("`layout`")?);
    assert!(at("`entities`")? < at(r#"`architect` name="slop" part="bank""#)?);
    assert!(at(r#"name="weak" part="shop""#)? < at(r#"`architect` name="report""#)?);
    Ok(())
}

/// An agent is told its part, and what it is to do with what it finds; one that comes too early is refused.
#[test]
fn an_agent_is_told_its_part() -> Result<()> {
    let place = made("part")?;
    let (_, told) = run(&place, &["told", "slop", "--part", "bank"])?;
    assert!(told.contains("Your part is what is in `bank`.") && told.contains("`note`"), "{told}");
    let (code, wrong) = run(&place, &["told", "slop", "--part", "nowhere"])?;
    let none = "there is no part `nowhere`, nor code in a directory so called: `bank`, `shop`";
    assert!(code == Some(1) && wrong.contains(none), "{wrong}");
    // Any directory with code is one too.
    let (_, told) = run(&place, &["told", "slop", "--part", "bank/"])?;
    assert!(told.contains("Your part is what is in `bank`."), "{told}");
    let (_, report) = run(&place, &["told", "report"])?;
    assert!(report.contains("Your answer is the report"), "{report}");
    let (code, early) = run(&place, &["told", "layout"])?;
    assert!(code == Some(1) && early.contains("`scope` comes first"), "{early}");
    Ok(())
}

/// Who looks again says it again: what it noted before in its part is forgotten, and nothing else.
#[test]
fn who_looks_again_says_it_again() -> Result<()> {
    let place = made("again")?;
    let index = Index::open(&place, &Cache::own()?)?;
    for (author, path) in [("slop", "bank/a.py"), ("slop", "shop/b.py"), ("weak", "bank/a.py")] {
        let note = Note {
            path: path.to_owned(),
            symbol: String::new(),
            author: author.to_owned(),
            text: "old".to_owned(),
        };
        note::db::add(&index.store, &note)?;
    }
    let (code, told) = run(&place, &["told", "slop", "--part", "bank"])?;
    assert_eq!(code, Some(0), "{told}");
    let left = |author: &str| -> Result<Vec<String>> {
        Ok(note::db::by(&index.store, author)?.iter().map(|note| note.path.clone()).collect())
    };
    assert_eq!(left("slop")?, ["shop/b.py"]);
    assert_eq!(left("weak")?, ["bank/a.py"]);
    Ok(())
}
