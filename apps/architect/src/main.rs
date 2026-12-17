//! `architect`: has agents judge and describe a codebase, many at once, on any endpoint that speaks as those of
//! `OpenAI` do. The linter says whether what they did holds.

use std::{env, path::PathBuf, process::ExitCode};

use anyhow::{Context as _, Result};
use chat::Endpoint;
use clap::{Parser, Subcommand};
use index::Index;
use runner::{Limits, Outcome, Run};
use source::Cache;
use store::{Note, note};
use team::Team;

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
    /// Say all that one of them is told: to give to an agent of your own.
    Told { name: String },
    /// Have them work: the code they look at is sent to the endpoint, and what that takes is paid for.
    Run {
        /// Those that are to; all of them without one.
        names: Vec<String>,
        /// The model that answers, as the endpoint calls it.
        #[arg(long)]
        model: String,
        /// The endpoint, up to `/chat/completions`.
        #[arg(long, default_value = "https://openrouter.ai/api/v1")]
        url: String,
        /// The environment variable that has the key for it; empty where none is needed.
        #[arg(long, default_value = "OPENROUTER_API_KEY")]
        key: String,
        /// How many work at once.
        #[arg(long, default_value_t = 4)]
        parallel: usize,
        /// How many answers each piece of work may take.
        #[arg(long, default_value_t = 60)]
        turns: u32,
        /// How many tokens each piece of work may take.
        #[arg(long, default_value_t = 1_000_000)]
        tokens: u64,
    },
    /// Show what they found, by where it is.
    Notes {
        /// Of these; of all of them without one.
        names: Vec<String>,
    },
}

/// 0: all is well. 1: something is not done. 2: it did not work.
fn main() -> ExitCode {
    run().unwrap_or_else(|error| {
        say::error(&format!("{error:#}"));
        ExitCode::from(2)
    })
}

fn run() -> Result<ExitCode> {
    let Arguments { directory, command } = Arguments::parse();
    let directory = directory.canonicalize().with_context(|| directory.display().to_string())?;
    let cache = Cache::own()?;
    match command {
        Command::List => say::line(&Team::of(&directory, &cache)?.says()?.join("\n")),
        Command::Told { name } => {
            let team = Team::of(&directory, &cache)?;
            say::line(&team.told(team.ready(&name)?));
        }
        Command::Run { names, model, url, key, parallel, turns, tokens } => {
            let key = if key.is_empty() {
                None
            } else {
                Some(
                    env::var(&key)
                        .with_context(|| format!("{key}, which has the key for {url}"))?,
                )
            };
            let endpoint = Endpoint::new(&url, key, &model);
            let limits = Limits { turns, tokens };
            let run = Run { directory, cache, endpoint, limits, parallel };
            let outcomes = run.work(&names, &|text| drop(say::line(text)))?;
            for one in &outcomes {
                say::line(&told(one));
            }
            let tokens: u64 = outcomes.iter().map(|one| one.tokens).sum();
            let open = outcomes.iter().filter(|one| one.trouble.is_some()).count();
            say::line(&format!(
                "\n{} pieces of work, {open} not done, {tokens} tokens; `architect notes` has what was found",
                outcomes.len()
            ));
            return Ok(ExitCode::from(u8::from(open > 0)));
        }
        Command::Notes { names } => {
            let index = Index::open(&directory, &cache)?;
            let team = Team::of(&directory, &cache)?;
            let all = team.all().iter().map(|one| &one.definition.name);
            for name in all.filter(|name| names.is_empty() || names.contains(name)) {
                let notes = note::db::by(&index.store, name)?;
                say::line(&notes.iter().map(noted).collect::<Vec<_>>().join("\n"));
            }
        }
    }
    Ok(ExitCode::SUCCESS)
}

/// What came of `one`, in words.
fn told(one: &Outcome) -> String {
    let Outcome { says, missing, trouble, turns, tokens, .. } = one;
    let mut lines = vec![format!("\n## {} ({turns} answers, {tokens} tokens)", one.title())];
    lines.extend(trouble.iter().map(|trouble| format!("not done: {trouble}")));
    lines.extend(missing.iter().map(|missing| format!("- {missing}")));
    lines.push(says.trim().to_owned());
    lines.join("\n")
}

/// What was noted, and where.
fn noted(note: &Note) -> String {
    let Note { path, symbol, author, text } = note;
    let at = if symbol.is_empty() { path.clone() } else { format!("{path}:{symbol}") };
    format!("{at}\n  {author}: {text}")
}
