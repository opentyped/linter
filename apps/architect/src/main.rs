//! `architect`: says how to have agents judge and describe a codebase, each as one of an agent's own, with the
//! tools of `mcp`. The linter says whether what they did holds.

use std::{
    io::{Write as _, stdout},
    path::PathBuf,
    process::ExitCode,
};

use agents::{Name, Question, order};
use anyhow::{Context as _, Result};
use clap::{Parser, Subcommand};
use index::Index;
use source::Cache;
use store::{Note, note};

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
    /// List them, in the order they work, and whose work holds.
    List,
    /// Say how to have them judge this repository: which agents to start, in which order, and who sums up.
    Plan,
    /// Say all that one of them is told: to give to an agent of your own.
    Told {
        name: String,
        /// The directory it is to judge; all of the code without one.
        #[arg(long)]
        subject: Option<String>,
    },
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
    let cache = Cache::own()?;
    // What the tools of `mcp` answer, the same.
    let asked = match command {
        Command::List => Question::Architects {},
        Command::Plan => Question::Plan {},
        Command::Told { name, subject } => Question::Architect { name, subject },
        Command::Notes { names } => {
            let (all, index) = (order(&directory, &cache)?, Index::open(&directory, &cache)?);
            let asked = |name: &&Name| names.is_empty() || names.contains(&name.to_string());
            for name in all.iter().filter(asked) {
                for note in note::db::by(&index.store, name.as_ref())?.iter() {
                    line(&noted(note));
                }
            }
            return Ok(ExitCode::SUCCESS);
        }
    };
    line(&asked.answer(&directory, &cache)?);
    Ok(ExitCode::SUCCESS)
}

/// What was noted, and where.
fn noted(note: &Note) -> String {
    format!("{}\n  {}: {}", note.at(), note.author, note.text)
}

/// Says `text`, and whether somebody still reads: one that went away (`| head`) is no error.
fn line(text: &str) -> bool {
    writeln!(stdout(), "{}", text.trim_end()).is_ok()
}
