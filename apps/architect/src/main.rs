//! `architect`: has agents judge and describe a codebase, many at once, on any endpoint that speaks as those of
//! `OpenAI` do. The linter says whether what they did holds.

use std::{
    env,
    io::{Write as _, stdout},
    path::PathBuf,
    process::ExitCode,
    sync::Arc,
};

use anyhow::{Context as _, Result};
use clap::{Parser, Subcommand};
use index::Index;
use runner::{Endpoint, Limits, Outcome, Run};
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
        /// How many tokens each piece of work may take; any number when it is 0.
        #[arg(long, default_value_t = 1_000_000)]
        tokens: u64,
    },
    /// Show what they found, by where it is.
    Notes {
        /// Of these; of all of them without one.
        names: Vec<String>,
    },
}

/// 0: all is well. 1: it did not work. 2: something is not done.
#[tokio::main]
async fn main() -> Result<ExitCode> {
    let Arguments { directory, command } = Arguments::parse();
    let directory = directory.canonicalize().with_context(|| directory.display().to_string())?;
    let cache = Cache::own()?;
    match command {
        Command::List => {
            line(&Team::of(&directory, &cache)?.says()?.join("\n"));
        }
        Command::Told { name } => {
            let team = Team::of(&directory, &cache)?;
            line(&team.told(team.ready(&name)?));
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
            let endpoint = Endpoint { url, key, model };
            let limits = Limits { turns, tokens };
            return work(&Run { directory, cache, endpoint, limits, parallel }, &names).await;
        }
        Command::Notes { names } => {
            let index = Index::open(&directory, &cache)?;
            let team = Team::of(&directory, &cache)?;
            let all = team.all().iter().map(|one| &one.definition.name);
            for name in all.filter(|name| names.is_empty() || names.contains(name)) {
                for note in note::db::by(&index.store, name)?.iter() {
                    line(&noted(note));
                }
            }
        }
    }
    Ok(ExitCode::SUCCESS)
}

/// Has those called `names` work, and says what came of it.
async fn work(run: &Run, names: &[String]) -> Result<ExitCode> {
    let told = |text: &str| {
        line(text);
    };
    let outcomes = run.work(names, Arc::new(told)).await?;
    for one in &outcomes {
        line(&came(one));
    }
    let tokens: u64 = outcomes.iter().map(|one| one.tokens).sum();
    let open = outcomes.iter().filter(|one| one.trouble.is_some()).count();
    // What a model says in its answer is gone with it: only what it noted stays.
    let index = Index::open(&run.directory, &run.cache)?;
    let mut names: Vec<&str> = outcomes.iter().map(|one| one.architect.as_str()).collect();
    names.dedup();
    let notes = names.iter().map(|name| note::db::by(&index.store, name).map(|all| all.len()));
    let notes: usize = notes.sum::<Result<usize>>()?;
    let kept = match notes {
        0 => "nothing was noted".to_owned(),
        _ => format!("{notes} notes: `architect notes` has them"),
    };
    line(&format!("\n{} pieces of work, {open} not done, {tokens} tokens; {kept}", outcomes.len()));
    Ok(ExitCode::from(if open > 0 { 2 } else { 0 }))
}

/// What came of `one`, in words.
fn came(one: &Outcome) -> String {
    let Outcome { says, trouble, turns, tokens, cost, .. } = one;
    let cost = cost.map(|cost| format!(", ${cost:.4}")).unwrap_or_default();
    let mut lines = vec![format!("\n## {} ({turns} answers, {tokens} tokens{cost})", one.title())];
    lines.extend(trouble.iter().map(|trouble| format!("not done: {trouble}")));
    lines.push(says.trim().to_owned());
    lines.join("\n")
}

/// What was noted, and where.
fn noted(note: &Note) -> String {
    format!("{}\n  {}: {}", note.at(), note.author, note.text)
}

/// Says `text`, and whether somebody still reads: one that went away (`| head`) is no error.
fn line(text: &str) -> bool {
    writeln!(stdout(), "{}", text.trim_end()).is_ok()
}
