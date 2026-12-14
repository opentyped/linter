//! `linter`: holds a codebase to its `arch.spec`.

mod check;
mod graph;
mod mcp;
mod output;

use std::{path::PathBuf, process::ExitCode};

use anyhow::Result;
use clap::{Parser, Subcommand};
use repo::Repo;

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
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Say what is not as the spec says, and is not in arch.view. Exits 1 when something is.
    Check,
    /// Accept arch.spec and the modules it names as they are now.
    Lock,
    /// Keep in arch.view what is there of the repository now: what it uses, its clusters, and
    /// of the problems it knows those that are left.
    View {
        /// Know the new problems too: later checks fail only for others.
        #[arg(long)]
        accept: bool,
    },
    /// Look into the code.
    Graph {
        #[command(subcommand)]
        ask: graph::Ask,
    },
    /// Serve the same to agents, over the Model Context Protocol.
    Mcp,
}

/// 0: nothing found. 1: findings. 2: the check itself did not work.
fn main() -> ExitCode {
    run().unwrap_or_else(|error| {
        output::error(&format!("{error:#}"));
        ExitCode::from(2)
    })
}

fn run() -> Result<ExitCode> {
    let arguments = Arguments::parse();
    let cache = repo::cache()?;
    let open = || Repo::open(&arguments.directory, &cache);
    match arguments.command {
        Command::Check => return check::run(&open()?, arguments.json),
        Command::Lock => {
            let repo = open()?;
            repo.lock(&repo.current()?)?;
        }
        Command::View { accept } => {
            let repo = open()?;
            let mut checked = repo.check(&repo.locked()?)?;
            if !accept {
                repo.seen()?.unwrap_or_default().know(&mut checked.findings);
                checked.findings.findings.clear();
            }
            repo.see(&checked.view())?;
        }
        Command::Graph { ask } => {
            let repo = open()?;
            let answer = ask.answer(&repo.graph(&repo.locked()?)?)?;
            if arguments.json {
                output::line(&serde_json::to_string_pretty(&answer)?);
            } else {
                output::line(&graph::text(&answer, 0).join("\n"));
            }
        }
        Command::Mcp => mcp::serve(open)?,
    }
    Ok(ExitCode::SUCCESS)
}
