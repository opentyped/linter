//! `linter`: holds a codebase to its `arch.spec`.

mod check;
mod graph;
mod mcp;
mod offer;
mod outline;
mod output;
mod overview;
mod place;
mod search;

use std::{path::PathBuf, process::ExitCode};

use anyhow::Result;
use catalog::Example;
use clap::{Parser, Subcommand};
use host::Programs;
use repo::Repo;
use serde_json::Value;

use crate::offer::Described;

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
    /// Show the whole project at once: its layers, what each is for, how large it is and what it
    /// uses.
    Overview,
    /// Find the code that is about something, in plain words: with what uses it and what it uses.
    Search {
        question: String,
        /// The most to answer.
        #[arg(long, default_value_t = search::MAX)]
        max: usize,
    },
    /// Find what is like one function or type: before another one is written, or two become one.
    Like {
        /// A name, or `path:name`.
        name: String,
        /// The most to answer.
        #[arg(long, default_value_t = search::MAX)]
        max: usize,
    },
    /// Show code without what is inside of it: files, and how what they declare is named, taken
    /// and returned.
    Outline {
        /// A file, a directory, or a layer as `sdk/graph`; everything when it is not said.
        at: Option<String>,
        /// Only what can be named from outside.
        #[arg(long)]
        public: bool,
    },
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
    let open = || Repo::open(&arguments.directory, &cache);
    match arguments.command {
        Command::Init => {
            output::line(&offer::init(&arguments.directory, &cache)?);
            output::line("Now `linter check`; `linter view --accept` keeps what is wrong today.");
        }
        Command::Catalog => list(&offer::list(&offer::catalog()?), arguments.json)?,
        // One of a release can be asked of where there is no spec yet.
        Command::Describe { names } => {
            let repo = Repo::find(&arguments.directory, &cache)?;
            let one = |name: &String| offer::describe(repo.as_ref(), name);
            tell(&names.iter().map(one).collect::<Result<Vec<_>>>()?, arguments.json)?;
        }
        Command::Add { names } => {
            let added = offer::add(&mut open()?, &names)?;
            if arguments.json {
                return show(&serde_json::to_value(&added)?, true).map(|()| ExitCode::SUCCESS);
            }
            added.added.iter().for_each(|name| output::line(&format!("added {name}")));
            if !added.locked {
                output::line("arch.spec was changed before: `linter lock`, if that is meant");
            }
        }
        Command::Check { paths, no_run } => {
            let programs = if no_run { Programs::Leave } else { Programs::Run };
            return check::run(&open()?, &paths, programs, arguments.json);
        }
        Command::Place { path } => show(&place::answer(&open()?, &path)?, arguments.json)?,
        shown @ (Command::Overview
        | Command::Outline { .. }
        | Command::Search { .. }
        | Command::Like { .. }) => output::line(see(&open()?, &shown)?.trim_end()),
        Command::Lock { update } => offer::relock(&open()?, update)?,
        Command::View { accept } => keep(&open()?, accept)?,
        Command::Graph { ask } => {
            let repo = open()?;
            let answer = ask.answer(&repo.graph(&repo.locked()?)?)?;
            show(&answer, arguments.json)?;
        }
        Command::Mcp { anywhere } => {
            let here = Some(arguments.directory.as_path()).filter(|_| !anywhere);
            mcp::serve(here, &cache)?;
        }
    }
    Ok(ExitCode::SUCCESS)
}

/// What `shown`, a command that shows code, shows of `repo`.
fn see(repo: &Repo, shown: &Command) -> Result<String> {
    match shown {
        Command::Outline { at, public } => outline::answer(repo, at.as_deref(), *public, None),
        Command::Search { question, max } => search::about(repo, question, *max),
        Command::Like { name, max } => search::like(repo, name, *max),
        _ => overview::answer(repo),
    }
}

/// Keeps what there is of `repo` now in its arch.view; the new problems too when they are to be
/// accepted.
fn keep(repo: &Repo, accept: bool) -> Result<()> {
    let mut checked = repo.check(&repo.locked()?, Programs::Run)?;
    if !accept {
        let now = checked.view();
        repo.seen()?.unwrap_or_default().know(&now, &mut checked.findings);
        checked.findings.findings.clear();
    }
    repo.see(&checked.view())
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
