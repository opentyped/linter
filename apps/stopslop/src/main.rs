//! Check a codebase against its `stopslop.spec`, explore it and guide agents through it.

mod annotations;
mod api;
mod docs;
mod project;
mod search;
mod server;
mod workflow;

use std::{
    io::{Write, stderr, stdout},
    path::PathBuf,
    process::ExitCode,
};

use anyhow::Result;
use clap::{
    ArgMatches, CommandFactory as _, FromArgMatches as _, Parser, Subcommand,
    error::{ContextKind, ContextValue, ErrorKind},
};
use command::Command;
use download::Cache;
use error::Error;
use toolbox::activity::{Journal, Origin, Target};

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
    /// Create stopslop/stopslop.db and ignore /stopslop/ in Git. Run seed next.
    Init,
    /// Refresh bundled skills and tasks. Install missing or unchanged default workflows and templates.
    Seed,
    /// Find code and follow dependencies.
    #[command(subcommand, version)]
    Search(search::Search),
    /// Read and maintain project documentation.
    #[command(subcommand)]
    Docs(toolbox::Docs),
    /// Read and maintain notes on lines, files and directories.
    #[command(subcommand)]
    Annotations(toolbox::Annotations),
    /// Run an agent workflow.
    Workflow(workflow::Workflow),
    /// Print the UI server `OpenAPI` document without opening a project.
    Openapi,
    /// Show it as a page on this machine: files, how they depend and cluster, and what is wrong.
    Ui(server::Options),
}

fn main() -> ExitCode {
    let (arguments, command) = match parse() {
        Ok(arguments) => arguments,
        Err(error) => return usage(&error),
    };
    let json = arguments.json;
    let managed = matches!(&arguments.task, Task::Ui(options) if options.managed);
    let status = if matches!(arguments.task, Task::Search(_)) { 1 } else { 2 };
    // VS Code watches the database and runs annotations read on changes. Logging it would loop.
    let result = if matches!(
        arguments.task,
        Task::Openapi | Task::Ui(_) | Task::Annotations(toolbox::Annotations::Read { .. })
    ) {
        arguments.run(&mut Target::default()).map_err(Error::from)
    } else {
        let directory = arguments.directory.clone();
        Journal::new(Origin::Cli)
            .record(&directory, &command, |link| arguments.run(link).map_err(Error::from))
    };
    result.unwrap_or_else(|error| {
        // MCP reads one JSON startup record from stdout and leaves stderr to the server.
        if managed && json {
            return fail(stdout().lock(), &error, json, status);
        }
        fail(stderr().lock(), &error, json, status)
    })
}

fn parse() -> Result<(Arguments, String), clap::Error> {
    let matches = Arguments::command().try_get_matches()?;
    let mut names = Vec::new();
    let mut branch: &ArgMatches = &matches;
    while let Some((name, rest)) = branch.subcommand() {
        names.push(name);
        branch = rest;
    }
    Ok((Arguments::from_arg_matches(&matches)?, names.join(" ")))
}

fn usage(error: &clap::Error) -> ExitCode {
    // A global flag can follow invalid input, but not the -- separator.
    let mut flags = std::env::args_os().skip(1).take_while(|arg| arg != "--");
    if !error.use_stderr() || !flags.any(|arg| arg == "--json") {
        let success = error.print().is_ok() && !error.use_stderr();
        return ExitCode::from(if success { 0 } else { 2 });
    }
    // UnknownArgument puts raw input in InvalidArg instead of a declared field.
    let public = if error.kind() != ErrorKind::UnknownArgument
        && let Some(field) = error.get(ContextKind::InvalidArg)
    {
        let reason = match error.get(ContextKind::ValidValue) {
            Some(ContextValue::Strings(choices)) if choices.is_empty() => {
                "Expected a value".to_owned()
            }
            Some(choices) => format!("Expected {choices}"),
            None => error.kind().to_string(),
        };
        Error::invalid_argument(format!("{field}: {reason}")).field(field.to_string(), reason)
    } else {
        Error::invalid_argument(error.kind().to_string())
    };
    fail(stderr().lock(), &public, true, 2)
}

fn fail(mut out: impl Write, error: &Error, json: bool, status: u8) -> ExitCode {
    let written = if json {
        serde_json::to_writer(&mut out, error).is_ok() && writeln!(out).is_ok()
    } else {
        writeln!(out, "error: {error}").is_ok()
    };
    ExitCode::from(if written { status } else { 2 })
}

impl Arguments {
    fn run(self, link: &mut Target) -> Result<ExitCode> {
        let Self { directory, json, task } = self;
        match task {
            Task::Command(command) => {
                let output = command
                    .run(&directory, &Cache::locate()?)
                    .map_err(|error| ::workflow::guide_setup(&directory, error))?;
                let text =
                    if json { serde_json::to_string_pretty(&output)? } else { output.to_string() };
                io::line(&mut stdout(), &text)?;
                Ok(ExitCode::from(u8::from(output.has_findings())))
            }
            Task::Init => project::init(&directory, json).map(|()| ExitCode::SUCCESS),
            Task::Seed => project::seed(&directory, json).map(|()| ExitCode::SUCCESS),
            Task::Search(search) => search.run(&directory, json).map(|()| ExitCode::SUCCESS),
            Task::Docs(action) => {
                docs::run(action, &directory, json, link).map(|()| ExitCode::SUCCESS)
            }
            Task::Annotations(action) => {
                annotations::run(action, &directory, json).map(|()| ExitCode::SUCCESS)
            }
            Task::Workflow(workflow) => workflow.run(&directory, json, link),
            Task::Openapi => {
                io::line(&mut stdout(), &serde_json::to_string_pretty(&api::openapi())?)?;
                Ok(ExitCode::SUCCESS)
            }
            Task::Ui(options) => {
                server::serve(&directory, &Cache::locate()?, options, json)?;
                Ok(ExitCode::SUCCESS)
            }
        }
    }
}
