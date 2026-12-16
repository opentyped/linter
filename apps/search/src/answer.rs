//! What can be asked, and how it is answered.

use anyhow::{Result, ensure};
use clap::Subcommand;
use repo::Repo;
use serde::Serialize;
use store::{Note, Store, Symbol, Usage, about, note, symbol, usage};

/// How many are answered when nobody says.
const MAX: u32 = 8;

/// What can be asked.
#[derive(Subcommand)]
pub(crate) enum Ask {
    /// What is about a question, in plain words.
    About {
        question: Vec<String>,
        #[arg(long, default_value_t = MAX)]
        max: u32,
    },
    /// What is called so: a name, or a part of one with `*`.
    Find {
        name: String,
        #[arg(long, default_value_t = 30)]
        max: u32,
    },
    /// One thing: its code, what uses it, what it uses, and what was noted on it.
    Show {
        /// A path, a name, or `path:name`.
        name: String,
    },
    /// What a file declares, each in one line.
    Outline { file: String },
    /// Note something on a file or on what is in it: it stays when the code changes.
    Note {
        /// A path, a name, or `path:name`.
        name: String,
        text: Vec<String>,
        /// Who says so.
        #[arg(long, default_value = "me")]
        by: String,
    },
}

/// What was found.
#[derive(Serialize)]
#[serde(untagged)]
pub(crate) enum Found {
    Symbols(Vec<Place>),
    One(Box<Shown>),
    Said { noted: String },
}

/// Something declared, and where.
#[derive(Serialize)]
pub(crate) struct Place {
    at: String,
    is: String,
}

/// Something, with what is around it.
#[derive(Serialize)]
pub(crate) struct Shown {
    #[serde(flatten)]
    place: Place,
    code: String,
    used_by: Vec<String>,
    uses: Vec<String>,
    notes: Vec<String>,
}

impl From<&Symbol> for Place {
    fn from(one: &Symbol) -> Self {
        Self { at: one.place(), is: one.says.clone() }
    }
}

impl Ask {
    pub(crate) fn answer(&self, repo: &Repo) -> Result<Found> {
        let lock = repo.kept.locked()?;
        let store = repo.index(&lock)?;
        let places = |found: &[Symbol]| Found::Symbols(found.iter().map(Place::from).collect());
        Ok(match self {
            Self::About { question, max } => {
                let question = question.join(" ");
                let vector = repo
                    .model(&lock)?
                    .and_then(|model| model.vectors(std::slice::from_ref(&question)).pop());
                let found = about(&store, &question, vector.as_deref(), *max as usize)?;
                ensure!(!found.is_empty(), "nothing here is about that: ask in other words");
                places(&found)
            }
            Self::Find { name, max } => {
                let found = symbol::db::named(&store, name, *max)?;
                ensure!(!found.is_empty(), "nothing is called `{name}`: `*` is any text");
                places(&found)
            }
            Self::Outline { file } => {
                let found = symbol::db::within(&store, &repo.folder.existing(file)?)?;
                ensure!(!found.is_empty(), "nothing is declared in {file}");
                places(&found)
            }
            Self::Show { name } => {
                Found::One(Box::new(shown(repo, &store, &symbol::db::one(&store, name)?)?))
            }
            Self::Note { name, text, by } => {
                let one = symbol::db::one(&store, name)?;
                let symbol = if one.kind == "file" { String::new() } else { one.name.clone() };
                let text = text.join(" ");
                ensure!(!text.trim().is_empty(), "there is nothing to note");
                note::db::add(
                    &store,
                    &Note { path: one.path.clone(), symbol, author: by.clone(), text },
                )?;
                Found::Said { noted: one.place() }
            }
        })
    }
}

fn shown(repo: &Repo, store: &Store, one: &Symbol) -> Result<Shown> {
    let file = one.kind == "file";
    let notes = note::db::of(store, &one.path)?
        .0
        .into_iter()
        .filter(|note| file || note.symbol == one.name);
    let notes = notes.map(|Note { symbol, author, text, .. }| match symbol.as_str() {
        "" => format!("{author}: {text}"),
        _ => format!("{author} on {symbol}: {text}"),
    });
    let by = |it: &Usage| format!("{} {} {}:{}", it.by.kind, it.by.name, it.by.path, it.line);
    let of = |it: &Usage| match (&it.of, &it.package) {
        (Some(of), _) => format!("{} {}:{}", it.name, of.path, of.lines.0),
        (None, Some(package)) => format!("{} of the package {package}", it.name),
        (None, None) => it.name.clone(),
    };
    Ok(Shown {
        place: Place::from(one),
        code: if file { String::new() } else { repo.folder.lines(&one.path, one.lines)? },
        used_by: usage::db::of(store, one)?.iter().map(by).collect(),
        uses: usage::db::by(store, one)?
            .iter()
            .filter(|it| it.of.is_some() || it.package.is_some())
            .map(of)
            .collect(),
        notes: notes.collect(),
    })
}

impl Found {
    /// It, to be read.
    pub(crate) fn says(&self) -> String {
        let place = |one: &Place| format!("{}  {}\n", one.at, one.is);
        match self {
            Self::Symbols(all) => all.iter().map(place).collect(),
            Self::Said { noted } => format!("noted on {noted}"),
            Self::One(one) => {
                let parts = [("note", &one.notes), ("used by", &one.used_by), ("uses", &one.uses)];
                let told = |(what, all): (&str, &Vec<String>)| {
                    all.iter().fold(String::new(), |says, it| says + "  " + what + " " + it + "\n")
                };
                let says = place(&one.place) + &parts.map(told).concat();
                says + &one.code
            }
        }
    }
}
