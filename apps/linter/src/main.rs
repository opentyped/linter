//! `linter`: holds a codebase to its `arch.spec`, and shows it.

mod feed;
mod output;
mod page;

use std::{path::PathBuf, process::ExitCode};

use anyhow::Result;
use clap::{Parser, Subcommand};
use command::Command;
use source::Cache;

#[derive(Parser)]
#[command(version, about)]
struct Arguments {
    /// A directory of the repository.
    #[arg(long, short = 'C', default_value = ".", global = true)]
    directory: PathBuf,
    /// Print JSON.
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    task: Task,
}

#[derive(Subcommand)]
enum Task {
    #[command(flatten)]
    Command(Command),
    /// Show it as a page on this machine: files, how they depend and cluster, and what is wrong.
    Ui {
        /// Where to serve it.
        #[arg(long, default_value_t = 4600)]
        port: u16,
    },
}

/// 0: nothing found. 1: findings. 2: the check itself did not work.
fn main() -> ExitCode {
    run().unwrap_or_else(|error| {
        output::error(&format!("{error:#}"));
        ExitCode::from(2)
    })
}

fn run() -> Result<ExitCode> {
    let Arguments { directory, json, task } = Arguments::parse();
    let cache = Cache::own()?;
    let command = match task {
        Task::Command(command) => command,
        Task::Ui { port } => {
            return page::serve(&directory, &cache, port).map(|()| ExitCode::SUCCESS);
        }
    };
    let answer = command.run(&directory, &cache)?;
    output::line(&if json { serde_json::to_string_pretty(&answer)? } else { answer.to_string() });
    Ok(ExitCode::from(u8::from(!answer.is_well())))
}
