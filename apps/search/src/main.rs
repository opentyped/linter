//! Finds its way in a codebase, for people and scripts.

mod answer;
mod output;

use std::{path::PathBuf, process::ExitCode};

use anyhow::Result;
use clap::{Parser, Subcommand};
use index::Index;
use source::Cache;

use crate::answer::Ask;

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
    let Command::Ask(ask) = ask else {
        let index = Index::init(&directory, &cache)?;
        output::line(&format!("{} is indexed", index.folder.root.display()));
        return Ok(());
    };
    let found = ask.answer(&Index::open(&directory, &cache)?)?;
    output::line(&if json { serde_json::to_string_pretty(&found)? } else { found.says() });
    Ok(())
}
