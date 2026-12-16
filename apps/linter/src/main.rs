//! `linter`: holds a codebase to its `arch.spec`.

mod architects;
mod check;
mod gaps;
mod graph;
mod look;
mod mcp;
mod offer;
mod outline;
mod output;
mod overview;
mod place;
mod search;
mod tools;

use std::{path::PathBuf, process::ExitCode};

use anyhow::Result;
use catalog::Example;
use clap::{Parser, Subcommand};
use host::Programs;
use repo::Repo;
use serde_json::Value;

use crate::{look::Look, offer::Described};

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
        /// Ask no rule that runs a program: nothing of a repository nobody trusts yet runs.
        #[arg(long)]
        no_run: bool,
    },
    /// Say which layers a file is in, or would be, and what it is held to there.
    Place { path: String },
    /// List the architects, agents that each judge one thing, in the order they work, and whose work
    /// holds.
    Architects,
    /// Say all that one of them is told, once those before it are done: to give to an agent.
    Architect { name: String },
    #[command(flatten)]
    Look(Look),
    /// Have arch.spec name the rules and languages of the release this program is of, and lock it.
    Upgrade,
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
    Mcp {
        /// This is not started where the repository is: each question has to say where that is.
        #[arg(long)]
        anywhere: bool,
        /// For this architect alone: only its tools, and only what it is to see.
        #[arg(long)]
        architect: Option<String>,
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
    let arguments = Arguments::parse();
    let cache = repo::cache()?;
    let here = arguments.directory.as_path();
    let open = || Repo::open(here, &cache);
    match arguments.command {
        Command::Init => {
            output::line(&offer::init(here, &cache)?);
            output::line("Now `linter check`; `linter view --accept` keeps what is wrong today.");
        }
        Command::Catalog => list(&offer::list(&offer::catalog()?), arguments.json)?,
        // One of a release can be asked of where there is no spec yet.
        Command::Describe { names } => {
            let repo = Repo::find(here, &cache)?;
            let one = |name: &String| offer::describe(repo.as_ref(), name);
            tell(&names.iter().map(one).collect::<Result<Vec<_>>>()?, arguments.json)?;
        }
        Command::Add { names } => {
            let added = offer::add(&mut open()?, &names)?;
            if arguments.json {
                return show(&serde_json::to_value(&added)?, true).map(|()| ExitCode::SUCCESS);
            }
            output::line(&added.says());
        }
        Command::Check { paths, no_run } => {
            let programs = if no_run { Programs::Leave } else { Programs::Run };
            return check::run(&open()?, &paths, programs, arguments.json);
        }
        Command::Place { path } => show(&place::answer(&open()?, &path)?, arguments.json)?,
        Command::Look(look) => output::line(look.answer(&open()?)?.trim_end()),
        Command::Lock { update } => {
            offer::relock(&open()?, update)?;
            output::line("locked");
        }
        Command::Upgrade => output::line(&offer::upgrade(&mut open()?)?),
        Command::View { accept } => keep(&open()?, accept)?,
        Command::Graph { ask } => {
            let repo = open()?;
            show(&ask.answer(&repo.graph(&repo.kept.locked()?)?, look::ALL)?, arguments.json)?;
        }
        Command::Architects => output::line(architects::list(here, &cache)?.trim_end()),
        Command::Architect { name } => output::line(&architects::told(here, &cache, &name)?),
        Command::Mcp { anywhere, architect } => {
            let architect = architect.map(|name| architects::ready(here, &cache, &name));
            let here = Some(here).filter(|_| !anywhere);
            mcp::serve(here, &cache, architect.transpose()?.as_ref())?;
        }
    }
    Ok(ExitCode::SUCCESS)
}

/// Keeps what there is of `repo` now in its arch.view; the new problems too when they are to be
/// accepted.
fn keep(repo: &Repo, accept: bool) -> Result<()> {
    let mut checked = repo.check(&repo.kept.locked()?, Programs::Run)?;
    if !accept {
        let now = checked.view();
        repo.kept.seen()?.unwrap_or_default().know(&now, &mut checked.findings);
        checked.findings.findings.clear();
    }
    repo.kept.see(&checked.view())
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

/// What each of `all` says of itself, to be read.
fn tell(all: &[Described], json: bool) -> Result<()> {
    if json {
        return show(&serde_json::to_value(all)?, true);
    }
    for Described { about, example, note, .. } in all {
        output::line(about);
        if let Some(Example { spec, findings }) = example {
            let findings = findings.trim();
            output::line(&format!(
                "\nHeld against its example:\n\n{spec}\n\nit finds:\n\n{findings}"
            ));
        }
        output::line(&note.as_ref().map(|note| format!("\n{note}\n")).unwrap_or_default());
    }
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
