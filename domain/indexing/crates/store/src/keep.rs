//! Keeping what was read of the code.

use std::collections::{BTreeMap, HashMap};

use anyhow::Result;
use graph::{Document, Graph, Mention};
use rusqlite::Connection;
use sha2::{Digest as _, Sha256};

use crate::{
    Store,
    models::{
        file::{self, File, Files},
        meaning::{self, Meaning},
        mention, origin, symbol, usage,
        word::{self, Words},
    },
};

/// What makes a vector of a text: alike ones for what means the same.
pub trait Encoder {
    /// What it is called: vectors of another are no use.
    fn name(&self) -> &str;

    /// One for each of `texts`.
    fn vectors(&self, texts: &[String]) -> Vec<Vec<f32>>;
}

/// The code, as it was read.
pub struct Code<'a> {
    /// What is declared in it, and what uses what.
    pub graph: &'a Graph,
    /// The text of each declaration.
    pub texts: &'a [Document],
    /// Where names are written, and it is not known of what.
    pub mentions: &'a [Mention],
}

/// What `text` is known by: the same for the same text.
fn mark(text: &Document) -> Vec<u8> {
    Sha256::digest(&text.text).to_vec()
}

impl Store {
    /// Keeps `code`, as what `stamp` is of. What was
    /// read before goes, but for what `encoder` made of a text that is still there.
    ///
    /// # Errors
    ///
    /// When it cannot be written.
    pub fn keep(&self, stamp: &str, code: &Code, encoder: Option<&impl Encoder>) -> Result<()> {
        let Code { graph, texts, mentions } = code;
        self.write(|on| {
            // What is of others first.
            mention::db::clear(on)?;
            usage::db::clear(on)?;
            symbol::db::clear(on)?;
            file::db::clear(on)?;
            let file = |(id, file): (u32, &graph::File)| File {
                id,
                path: file.path.clone(),
                language: file.language.as_ref().map(|it| it.definition.name.clone()),
                test: file.test,
            };
            file::db::add(on, Files((0..).zip(&graph.files).map(file).collect()))?;
            let marks: HashMap<u32, Vec<u8>> =
                texts.iter().map(|text| (text.node, mark(text))).collect();
            symbol::db::add(on, graph, &marks)?;
            usage::db::add(on, graph)?;
            mention::db::add(on, mentions)?;
            let words = |text: &Document| Words {
                symbol: text.node,
                words: text.terms().into_iter().collect(),
            };
            word::db::replace(on, &texts.iter().map(words).collect::<Vec<_>>())?;
            if let Some(encoder) = encoder {
                encode(on, texts, encoder)?;
            }
            origin::db::keep(on, &Self::code(stamp))
        })
    }
}

/// Keeps what each of `texts` means that nothing is known of yet, and forgets what is gone.
fn encode(on: &Connection, texts: &[Document], encoder: &impl Encoder) -> Result<()> {
    meaning::db::tidy(on, encoder.name())?;
    let mut new: BTreeMap<Vec<u8>, String> = BTreeMap::new();
    for text in texts {
        let mark = mark(text);
        if !meaning::db::has(on, &mark)? {
            new.entry(mark).or_insert_with(|| text.text.clone());
        }
    }
    let (marks, new): (Vec<Vec<u8>>, Vec<String>) = new.into_iter().unzip();
    let made = marks.into_iter().zip(encoder.vectors(&new));
    let made: Vec<Meaning> = made.map(|(text, vector)| Meaning { text, vector }).collect();
    meaning::db::add(on, encoder.name(), made)
}
