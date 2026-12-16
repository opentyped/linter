//! Finds its way in a codebase, for people and scripts.

mod output;

use std::{path::PathBuf, process::ExitCode};

use anyhow::Result;
use ask::Ask;
use clap::{Parser, Subcommand};
use index::Index;
use source::Cache;

/// Finds its way in a codebase: what is about a question, what uses what, what was noted.
#[derive(Parser)]
#[command(version)]
struct Arguments {
    /// A directory of the repository.
    #[arg(short = 'C', long, default_value = ".", global = true)]
    directory: PathBuf,
    /// Print JSON.
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    ask: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Make an index of the repository: it is kept in `arch/`, and follows the code from then on.
    Init,
    /// Keep the index as the code is for as long as this runs: every answer is quick then.
    Watch,
    #[command(flatten)]
    Ask(Ask),
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            output::error(&format!("{error:#}"));
            ExitCode::from(2)
        }
    }
}

fn run() -> Result<()> {
    let Arguments { directory, json, ask } = Arguments::parse();
    let cache = Cache::own()?;
    match ask {
        Command::Init => {
            let index = Index::init(&directory, &cache)?;
            output::line(&format!("{} is indexed", index.folder.root.display()));
        }
        Command::Watch => {
            let index = Index::open(&directory, &cache)?;
            output::line(&format!("{} is watched", index.folder.root.display()));
            index.watch(|| output::line("the code changed, and is indexed"))?;
        }
        Command::Ask(ask) => {
            let found = ask.answer(&Index::open(&directory, &cache)?)?;
            output::line(&if json {
                serde_json::to_string_pretty(&found)?
            } else {
                found.to_string()
            });
        }
    }
    Ok(())
}
