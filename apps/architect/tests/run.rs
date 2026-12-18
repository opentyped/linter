//! The program, run on a repository of its own: it says how agents of an agent's own are to judge it.

use std::{
    fs::{create_dir_all, remove_dir_all, write},
    path::{Path, PathBuf},
    process::Command,
};

use anyhow::{Context as _, Result};
use download::Cache;
use git2::Repository;
use index::Index;
use store::Note;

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
    assert!(at("`entities`")? < at(r#"`architect` name="slop""#)?);
    assert!(at(r#"`architect` name="weak""#)? < at(r#"`architect` name="report""#)?);
    assert!(!plan.contains("part="), "{plan}");
    Ok(())
}

/// An agent is told its subject, free to look anywhere, and what it is to do with what it finds; one that comes
/// too early is refused.
#[test]
fn an_agent_is_told_its_subject() -> Result<()> {
    let place = made("subject")?;
    let (_, told) = run(&place, &["architect", "slop", "--subject", "bank/"])?;
    let subject = "Your subject is what is in `bank`: judge that. Look anywhere else";
    assert!(told.contains(subject) && told.contains("`note`"), "{told}");
    assert!(told.contains("the tools of the MCP server `linter`, all of them"), "{told}");
    let (code, wrong) = run(&place, &["architect", "slop", "--subject", "nowhere"])?;
    assert!(code == Some(1) && wrong.contains("there is no code in `nowhere`"), "{wrong}");
    // Who sums up comes after all the others.
    let (code, report) = run(&place, &["architect", "report"])?;
    assert!(code == Some(1) && report.contains("`scope` comes first"), "{report}");
    let (code, early) = run(&place, &["architect", "layout"])?;
    assert!(code == Some(1) && early.contains("`scope` comes first"), "{early}");
    Ok(())
}

/// Who looks again says it again: what it noted before of its subject is forgotten, and nothing else.
#[test]
fn who_looks_again_says_it_again() -> Result<()> {
    let place = made("again")?;
    let index = Index::open(&place, &Cache::locate()?)?;
    for (author, path) in [("slop", "bank/a.py"), ("slop", "shop/b.py"), ("weak", "bank/a.py")] {
        let note = Note {
            path: path.to_owned(),
            qualified: String::new(),
            author: author.to_owned(),
            text: "old".to_owned(),
        };
        index.store().notes().add(&note)?;
    }
    let (code, told) = run(&place, &["architect", "slop", "--subject", "bank"])?;
    assert_eq!(code, Some(0), "{told}");
    let left = |author: &str| -> Result<Vec<String>> {
        Ok(index
            .store()
            .notes()
            .find_by_author(author)?
            .iter()
            .map(|note| note.path.clone())
            .collect())
    };
    assert_eq!(left("slop")?, ["shop/b.py"]);
    assert_eq!(left("weak")?, ["bank/a.py"]);
    Ok(())
}

/// Who designs blind is told what it may read, and that it sees no code; it comes after what is asked is written.
#[test]
fn a_blind_designer_reads_only_what_is_asked() -> Result<()> {
    let place = made("blind")?;
    let (code, early) = run(&place, &["architect", "blindesign", "--subject", "bank"])?;
    assert!(
        code == Some(1)
            && early.contains("`requirements` comes first: there is no bank/requirements.md"),
        "{early}"
    );
    write(place.join("bank/requirements.md"), "It keeps money.\n")?;
    let (code, told) = run(&place, &["architect", "blindesign", "--subject", "bank"])?;
    assert_eq!(code, Some(0), "{told}");
    assert!(told.contains("you read `bank/requirements.md`, and nothing else"), "{told}");
    assert!(
        told.contains("You write `bank/concepts.md`") && !told.contains("all of them"),
        "{told}"
    );
    Ok(())
}
