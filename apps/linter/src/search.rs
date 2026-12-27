//! Finds its way in a codebase, for people and scripts.

use std::{io::stdout, path::Path};

use anyhow::Result;
use clap::Subcommand;
use download::Cache;
use index::{Index, Question, Watcher};

#[derive(Subcommand)]
pub(super) enum Search {
    /// Keep the index in the repository, in `arch/`, and get the model that finds code by what a question means.
    /// Without it the index is in your cache, and code is found by its words.
    Init,
    /// Keep the index as the code is for as long as this runs: every answer is quick then.
    Watch,
    #[command(flatten)]
    Question(Question),
}

impl Search {
    pub(super) fn run(self, directory: &Path, json: bool) -> Result<()> {
        let cache = Cache::locate()?;
        match self {
            Self::Init => {
                let index = Index::init(directory, &cache)?;
                io::line(&mut stdout(), &format!("{} is indexed", index.root().display()))?;
            }
            Self::Watch => {
                let index = Index::open(directory, &cache)?;
                let watcher = Watcher::new(&index)?;
                if !io::line(&mut stdout(), &format!("{} is watched", index.root().display()))? {
                    return Ok(());
                }
                let changed = || Ok(io::line(&mut stdout(), "the code changed, and is indexed")?);
                watcher.run(changed)?;
            }
            Self::Question(question) => {
                let answer = question.answer(&Index::open(directory, &cache)?)?;
                io::line(
                    &mut stdout(),
                    &if json { serde_json::to_string_pretty(&answer)? } else { answer.to_string() },
                )?;
            }
        }
        Ok(())
    }
}
