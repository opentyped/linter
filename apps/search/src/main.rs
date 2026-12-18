//! Finds its way in a codebase, for people and scripts.

use std::{
    io::{Write as _, stdout},
    path::PathBuf,
};

use anyhow::Result;
use clap::{Parser, Subcommand};
use index::{Index, Question, Watcher};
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
    let cache = Cache::own()?;
    match query {
        Command::Init => {
            let index = Index::init(&directory, &cache)?;
            line(&format!("{} is indexed", index.folder.root.display()));
        }
        Command::Watch => {
            let index = Index::open(&directory, &cache)?;
            line(&format!("{} is watched", index.folder.root.display()));
            Watcher::new(&index)?.run(|| line("the code changed, and is indexed"))?;
        }
        Command::Question(question) => {
            let answer = question.answer(&Index::open(&directory, &cache)?)?;
            line(&if json { serde_json::to_string_pretty(&answer)? } else { answer.to_string() });
        }
    }
    Ok(())
}

/// Says `text`, and whether somebody still reads: one that went away (`| head`) is no error.
fn line(text: &str) -> bool {
    writeln!(stdout(), "{}", text.trim_end()).is_ok()
}
