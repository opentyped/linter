//! `linter`: holds a codebase to its `arch.spec`, and shows it.

mod feed;
mod page;

use std::{
    io::{Write as _, stderr, stdout},
    path::PathBuf,
    process::ExitCode,
};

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
        drop(writeln!(stderr(), "error: {error:#}"));
        ExitCode::from(2)
    })
}

fn run() -> Result<ExitCode> {
    let Arguments { directory, json, task } = Arguments::parse();
    let cache = Cache::locate()?;
    let command = match task {
        Task::Command(command) => command,
        Task::Ui { port } => {
            return page::serve(&directory, &cache, port, line).map(|()| ExitCode::SUCCESS);
        }
    };
    let answer = command.run(&directory, &cache)?;
    line(&if json { serde_json::to_string_pretty(&answer)? } else { answer.to_string() });
    Ok(ExitCode::from(u8::from(answer.has_findings())))
}

/// Says `text`, and whether somebody still reads: one that went away (`| head`) is no error.
fn line(text: &str) -> bool {
    writeln!(stdout(), "{}", text.trim_end()).is_ok()
}
