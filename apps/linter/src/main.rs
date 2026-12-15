//! `linter`: holds a codebase to its `arch.spec`.

mod check;
mod graph;
mod mcp;
mod output;
mod place;

use std::{path::PathBuf, process::ExitCode};

use anyhow::Result;
use clap::{Parser, Subcommand};
use repo::{Lock, Repo};
use serde_json::Value;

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
    Check {
        /// Only what is wrong in these files or directories, as paths from here.
        paths: Vec<String>,
    },
    /// Say which layers a file is in, or would be, and what it is held to there.
    Place { path: String },
    /// Accept arch.spec as it is now, and what modules it names that were not locked yet.
    Lock {
        /// Ask every URL again, and take what it answers now.
        #[arg(long)]
        update: bool,
    },
    /// Keep in arch.view what is there of the repository now: what its layers use, and of
    /// the problems it knows those that are left.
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
        Command::Check { paths } => return check::run(&open()?, &paths, arguments.json),
        Command::Place { path } => show(&place::answer(&open()?, &path)?, arguments.json)?,
        Command::Lock { update } => {
            let repo = open()?;
            let known = if update { Lock::default() } else { repo.last()? };
            repo.lock(&repo.current(&known)?)?;
        }
        Command::View { accept } => {
            let repo = open()?;
            let mut checked = repo.check(&repo.locked()?)?;
            if !accept {
                let now = checked.view();
                repo.seen()?.unwrap_or_default().know(&now, &mut checked.findings);
                checked.findings.findings.clear();
            }
            repo.see(&checked.view())?;
        }
        Command::Graph { ask } => {
            let repo = open()?;
            let answer = ask.answer(&repo.graph(&repo.locked()?)?)?;
            show(&answer, arguments.json)?;
        }
        Command::Mcp => mcp::serve(open)?,
    }
    Ok(ExitCode::SUCCESS)
}

fn show(answer: &Value, json: bool) -> Result<()> {
    let text = if json {
        serde_json::to_string_pretty(answer)?
    } else {
        graph::text(answer, 0).join("\n")
    };
    output::line(&text);
    Ok(())
}
