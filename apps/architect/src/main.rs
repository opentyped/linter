//! `architect`: says how to have agents judge and describe a codebase, each as one of an agent's own, with the
//! tools of `mcp`. The linter says whether what they did holds.

use std::{io::stdout, path::PathBuf, process::ExitCode};

use anyhow::{Context as _, Result};
use clap::{Parser, Subcommand};
use download::Cache;
use index::Index;
use store::Note;
use team::{Question, Team};

#[derive(Parser)]
#[command(version, about)]
struct Arguments {
    /// A directory of the repository.
    #[arg(long, short = 'C', default_value = ".", global = true)]
    directory: PathBuf,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// What the tools of `mcp` answer, the same.
    #[command(flatten)]
    Question(Question),
    /// Show what they found, by where it is.
    Notes {
        /// Of these; of all of them without one.
        names: Vec<String>,
    },
}

/// 0: all is well. 1: it did not work.
fn main() -> Result<ExitCode> {
    let Arguments { directory, command } = Arguments::parse();
    let directory = directory.canonicalize().with_context(|| directory.display().to_string())?;
    let cache = Cache::locate()?;
    match command {
        Command::Question(question) => {
            io::line(&mut stdout(), &question.answer(&directory, &cache)?)?;
        }
        Command::Notes { names } => {
            let (team, index) = (Team::open(&directory, &cache)?, Index::open(&directory, &cache)?);
            let asked =
                team.names().filter(|name| names.is_empty() || names.contains(&name.to_string()));
            let notes = asked.map(|name| index.store().notes().find_by_author(name.as_ref()));
            for note in notes.collect::<Result<Vec<_>, _>>()?.iter().flatten() {
                // Nobody reads any more.
                if !io::line(&mut stdout(), &noted(note))? {
                    break;
                }
            }
        }
    }
    Ok(ExitCode::SUCCESS)
}

/// What was noted, and where.
fn noted(note: &Note) -> String {
    format!("{}\n  {}: {}", note.anchor(), note.author, note.text)
}
