//! What was kept is found again, by several at once.

use std::{
    collections::BTreeSet,
    fs::{create_dir_all, read_dir, remove_dir_all},
    path::{Path, PathBuf},
};

use anyhow::Result;
use graph::{File, Graph, Kind, Node, Reference, Span, Spelled, Target, Text};
use rayon::iter::{IntoParallelIterator as _, ParallelIterator as _};
use rusqlite::Connection;
use store::{Code, Encoder, Note, Notes, Store, Symbols, about, job, note, symbol, usage};

/// A vector that says how often a text has the letter `a`, and how often `b`.
struct Letters;

impl Encoder for Letters {
    fn name(&self) -> &'static str {
        "letters"
    }

    fn vectors(&self, texts: &[String]) -> Vec<Vec<f32>> {
        let count = |text: &String, letter: &str| {
            f32::from(u8::try_from(text.matches(letter).count()).unwrap_or(u8::MAX))
        };
        texts.iter().map(|text| vec![count(text, "a"), count(text, "b")]).collect()
    }
}

fn node(id: u32, file: u32, kind: Kind, name: &str) -> Node {
    let parent = (kind != Kind::File).then_some(if file == 0 { 0 } else { 2 });
    Node {
        id,
        file,
        parent,
        ..Node::new(kind, name, Span { first: id + 1, last: id + 1, ..Span::default() })
    }
}

/// `save` in `bank.x` is used by `pay` in `shop.x`.
fn code() -> (Graph, Vec<Text>) {
    let file = |path: &str, nodes| File { path: path.to_owned(), nodes, ..File::default() };
    let used = Reference {
        from: 3,
        line: 7,
        name: Spelled::new("bank.save"),
        origins: Vec::new(),
        target: Target::File(0),
        to: Some(1),
        test: false,
        imported: false,
    };
    let mut graph = Graph::default();
    graph.files = vec![file("bank.x", 0..2), file("shop.x", 2..4)];
    graph.nodes = vec![
        node(0, 0, Kind::File, "bank"),
        node(1, 0, Kind::Function, "save"),
        node(2, 1, Kind::File, "shop"),
        node(3, 1, Kind::Function, "pay"),
    ];
    graph.references = vec![used];
    let text = |node, name: &str, text: &str| Text { node, name: name.into(), text: text.into() };
    let texts = vec![text(1, "bank save", "keeps aaa"), text(3, "shop pay", "takes bbb")];
    (graph, texts)
}

fn store(name: &str) -> Result<(PathBuf, Store)> {
    let place = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if place.exists() {
        remove_dir_all(&place)?;
    }
    create_dir_all(&place)?;
    let store = Store::open(&place.join("a.db"))?;
    Ok((place, store))
}

#[test]
fn code_is_found_again() -> Result<()> {
    let (place, store) = store("code")?;
    let (graph, texts) = code();
    assert!(!store.is_of("first")?);
    store.keep("first", &Code { graph: &graph, texts: &texts, mentions: &[] }, Some(&Letters))?;
    assert!(store.is_of("first")? && !store.is_of("second")?);
    let save = symbol::db::one(&store, "save")?;
    assert_eq!((save.path.as_str(), save.lines), ("bank.x", (2, 2)));
    for name in ["sa*", "AV", "save"] {
        assert_eq!(symbol::db::named(&store, name, 9)?, Symbols(vec![save.clone()]), "{name}");
    }
    let users = usage::db::of(&store, &save)?;
    assert_eq!((users.len(), users[0].by.name.as_str(), users[0].line), (1, "pay", 7));
    // A file uses what is used in it.
    let used = usage::db::by(&store, &symbol::db::one(&store, "shop.x")?)?;
    assert_eq!(used[0].of.as_ref(), Some(&save));
    // By its words, whatever form they have, and by what it means.
    let names = |found: Symbols| -> Vec<String> { found.0.into_iter().map(|it| it.name).collect() };
    assert_eq!(names(about(&store, "who is keeping what?", None, 9)?), ["save"]);
    assert_eq!(names(about(&store, "", Some(&[0.0, 1.0]), 1)?), ["pay"]);
    // What was read before is gone, and what was said is not.
    let says = Note {
        path: "bank.x".into(),
        symbol: "save".into(),
        author: "me".into(),
        text: "slow".into(),
    };
    note::db::add(&store, &says)?;
    store.keep(
        "second",
        &Code { graph: &Graph::default(), texts: &[], mentions: &[] },
        Some(&Letters),
    )?;
    assert!(
        symbol::db::one(&store, "save").is_err() && about(&store, "keeping", None, 9)?.is_empty()
    );
    assert_eq!(note::db::of(&store, "bank.x")?, Notes(vec![says]));
    // Who closes it last leaves one file.
    drop(Store::open(&place.join("a.db"))?);
    drop(store);
    assert_eq!(read_dir(&place)?.count(), 1);
    Ok(())
}

#[test]
fn a_job_is_done_once() -> Result<()> {
    let (_, store) = store("work")?;
    let queue = job::db::queue(&store, "describe", 60)?;
    (0..40).try_for_each(|number| job::db::add(&queue, &number))?;
    let work = |worker: u32| -> Result<Vec<u32>> {
        let mut done = Vec::new();
        while let Some(job) = job::db::take(&queue, &worker.to_string())? {
            done.push(job.work()?);
            assert!(job.done()?);
        }
        Ok(done)
    };
    let done: Vec<Vec<u32>> = (0..4).into_par_iter().map(work).collect::<Result<_>>()?;
    let done: Vec<u32> = done.concat();
    assert_eq!((done.len(), BTreeSet::from_iter(done).len()), (40, 40));
    Ok(())
}

/// The tables may be others in the next version: what somebody said comes along.
#[test]
fn what_was_said_outlives_the_tables() -> Result<()> {
    let (place, store) = store("outlived")?;
    let (graph, texts) = code();
    store.keep("first", &Code { graph: &graph, texts: &texts, mentions: &[] }, Some(&Letters))?;
    drop(store);
    let path = place.join("a.db");
    let before = Connection::open(&path)?;
    before.execute_batch(
        "drop table note;
        create table note(id integer primary key, mood text, text text, author text, symbol text, path text);
        create index note_at on note(path);
        insert into note values (7, 'bad', 'slow', 'me', 'save', 'bank.x');
        pragma user_version = 1;",
    )?;
    drop(before);
    let store = Store::open(&path)?;
    let [path, symbol, author, text] = ["bank.x", "save", "me", "slow"].map(str::to_owned);
    assert_eq!(note::db::every(&store)?, Notes(vec![Note { path, symbol, author, text }]));
    assert_eq!(note::db::last(&store)?, 7);
    // The code is read again.
    assert!(!store.is_of("first")? && symbol::db::one(&store, "save").is_err());
    Ok(())
}
