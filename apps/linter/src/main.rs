//! `linter`: holds a codebase to its `arch.spec`.

mod check;
mod graph;
mod mcp;
mod offer;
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
    /// Write an arch.spec to begin with, for the languages that are here.
    Init,
    /// List the rules and languages there are.
    Catalog,
    /// Say what rules or languages are for, and how a spec says them.
    Describe {
        /// As `linter catalog` or arch.spec calls them; `arch.spec` is how one is written.
        #[arg(required = true)]
        names: Vec<String>,
    },
    /// Have arch.spec name rules or languages, so that it can use them.
    Add {
        /// As `linter catalog` calls them.
        #[arg(required = true)]
        names: Vec<String>,
    },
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
        Command::Init => {
            output::line(&offer::init(&arguments.directory, &cache)?);
            output::line("Now `linter check`; `linter view --accept` keeps what is wrong today.");
        }
        Command::Catalog => list(&offer::list(&offer::catalog()?), arguments.json)?,
        // One of a release can be asked of where there is no spec yet.
        Command::Describe { names } => names.iter().try_for_each(|name| {
            tell(&offer::describe(open().ok().as_ref(), name)?, arguments.json)
        })?,
        Command::Add { names } => {
            for added in offer::add(&mut open()?, &names)?.as_array().into_iter().flatten() {
                tell(added, arguments.json)?;
            }
        }
        Command::Check { paths } => return check::run(&open()?, &paths, arguments.json),
        Command::Place { path } => show(&place::answer(&open()?, &path)?, arguments.json)?,
        Command::Lock { update } => {
            let repo = open()?;
            if update {
                repo.lock(&repo.current(&Lock::default())?)?;
            } else {
                offer::relock(&repo)?;
            }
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

/// Each of `offers` on a line.
fn list(offers: &Value, json: bool) -> Result<()> {
    if json {
        return show(offers, true);
    }
    for one in offers.as_array().into_iter().flatten() {
        let said = |key: &str| one[key].as_str().unwrap_or_default();
        let (name, subject) = (said("name"), said("subject"));
        output::line(&format!("{subject:<13} {name:<11} {}", said("is")));
    }
    Ok(())
}

/// What `answer` says of itself, to be read; the rest of it after that.
fn tell(answer: &Value, json: bool) -> Result<()> {
    let (Some(about), false) = (answer["about"].as_str(), json) else { return show(answer, json) };
    output::line(about);
    if let Some(example) = answer.get("example") {
        let said = |key: &str| example[key].as_str().unwrap_or_default().trim().to_owned();
        output::line(&format!(
            "\nHeld against its example:\n\n{}\n\nit finds:\n\n{}",
            said("spec"),
            said("finds")
        ));
    }
    if let Some(how) = answer[offer::TO_HAVE].as_str() {
        output::line(&format!("\nTo have it: {how}"));
    }
    output::line("");
    Ok(())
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
