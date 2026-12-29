//! Finds its way in a codebase, for people and scripts.

use std::{io::stdout, path::Path};

use anyhow::Result;
use clap::Subcommand;
use download::Cache;
use index::{Index, Watcher, search::Query};

#[derive(Subcommand)]
pub(super) enum Search {
    /// Store the index in the project. Download the local search models for code,
    /// documents, annotations and workflows once per machine (about 95 MB).
    Init,
    /// Keep the index as the code is for as long as this runs: every answer is quick then.
    Watch,
    #[command(flatten)]
    Query(Query),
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
                let watcher = Watcher::new(directory, &cache)?;
                let ready = format!("{} is watched", watcher.root().display());
                if !io::line(&mut stdout(), &ready)? {
                    return Ok(());
                }
                let changed = || Ok(io::line(&mut stdout(), "the code changed, and is indexed")?);
                watcher.run(changed)?;
            }
            Self::Query(query) => {
                let result = query.run(&Index::open(directory, &cache)?)?;
                io::line(
                    &mut stdout(),
                    &if json {
                        serde_json::to_string_pretty(&result)?
                    } else {
                        io::terminal_text(&result.to_string())
                    },
                )?;
            }
        }
        Ok(())
    }
}
