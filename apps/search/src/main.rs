//! Finds its way in a codebase, for people and scripts.

mod answer;
mod output;

use std::{path::PathBuf, process::ExitCode};

use anyhow::Result;
use clap::{Parser, Subcommand};
use repo::Repo;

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
    let Arguments { directory, json, ask: Command::Ask(ask) } = Arguments::parse();
    let repo = Repo::open(&directory, &repo::cache()?)?;
    let found = ask.answer(&repo)?;
    output::line(&if json { serde_json::to_string_pretty(&found)? } else { found.says() });
    Ok(())
}
