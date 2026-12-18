//! Finds its way in a codebase, for people and scripts.

use std::{io::stdout, path::PathBuf};

use anyhow::Result;
use clap::{Parser, Subcommand};
use download::Cache;
use index::{Index, Question, Watcher};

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
    query: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Keep the index in the repository, in `arch/`, and get the model that finds code by what a question means.
    /// Without it the index is in your cache, and code is found by its words.
    Init,
    /// Keep the index as the code is for as long as this runs: every answer is quick then.
    Watch,
    #[command(flatten)]
    Question(Question),
}

fn main() -> Result<()> {
    let Arguments { directory, json, query } = Arguments::parse();
    let cache = Cache::locate()?;
    match query {
        Command::Init => {
            let index = Index::init(&directory, &cache)?;
            io::line(&mut stdout(), &format!("{} is indexed", index.root().display()))?;
        }
        Command::Watch => {
            let index = Index::open(&directory, &cache)?;
            io::line(&mut stdout(), &format!("{} is watched", index.root().display()))?;
            let changed = || Ok(io::line(&mut stdout(), "the code changed, and is indexed")?);
            Watcher::new(&index)?.run(changed)?;
        }
        Command::Question(question) => {
            let answer = question.answer(&Index::open(&directory, &cache)?)?;
            io::line(
                &mut stdout(),
                &if json { serde_json::to_string_pretty(&answer)? } else { answer.to_string() },
            )?;
        }
    }
    Ok(())
}
