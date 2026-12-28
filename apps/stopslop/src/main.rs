//! Check a codebase against its `stopslop.spec`, explore it and guide agents through it.

mod annotations;
mod api;
mod diagnostic;
mod docs;
mod project;
mod search;
mod server;
mod ui;
mod workflow;

use std::{
    io::stdout,
    path::{Path, PathBuf},
    process::ExitCode,
};

use anyhow::Result;
use clap::{Parser, Subcommand};
use command::Command;
use download::Cache;
use error::Error;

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
    /// Refresh bundled skills, tasks and unchanged default templates. Add missing workflows.
    Seed,
    /// Find code and follow dependencies.
    #[command(subcommand, version)]
    Search(search::Search),
    /// Read and maintain project documentation.
    #[command(subcommand)]
    Docs(toolbox::Docs),
    /// Read and maintain notes on source lines.
    #[command(subcommand)]
    Annotations(toolbox::Annotations),
    /// Run an agent workflow.
    Workflow(workflow::Workflow),
    /// Print the UI server `OpenAPI` document without opening a project.
    Openapi,
    /// Show it as a page on this machine: files, how they depend and cluster, and what is wrong.
    Ui(server::Options),
}

/// Checks return 1 for findings and search returns 1 for command errors.
/// Other errors, including failures to write diagnostics, return 2.
fn main() -> ExitCode {
    let arguments = match Arguments::try_parse() {
        Ok(args) => args,
        Err(error) => return diagnostic::parse_error(&error).unwrap_or_else(|_| ExitCode::from(2)),
    };
    let json = arguments.json;
    let failure = match arguments.task {
        Task::Search(_) => ExitCode::FAILURE,
        _ => ExitCode::from(2),
    };
    arguments.run().unwrap_or_else(|error| match diagnostic::report(&Error::from(error), json) {
        Ok(()) => failure,
        Err(_) => ExitCode::from(2),
    })
}

impl Arguments {
    fn run(self) -> Result<ExitCode> {
        let Self { directory, json, task } = self;
        match task {
            Task::Command(command) => execute(&command, &directory, json),
            Task::Init => project::init(&directory, json).map(|()| ExitCode::SUCCESS),
            Task::Seed => project::seed(&directory, json).map(|()| ExitCode::SUCCESS),
            Task::Search(search) => search.run(&directory, json).map(|()| ExitCode::SUCCESS),
            Task::Docs(action) => docs::run(action, &directory, json).map(|()| ExitCode::SUCCESS),
            Task::Annotations(action) => {
                annotations::run(action, &directory, json).map(|()| ExitCode::SUCCESS)
            }
            Task::Workflow(workflow) => workflow.run(&directory, json),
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

fn execute(command: &Command, directory: &Path, json: bool) -> Result<ExitCode> {
    let output = command
        .run(directory, &Cache::locate()?)
        .map_err(|error| ::workflow::guide_setup(directory, error))?;
    let text = if json { serde_json::to_string_pretty(&output)? } else { output.to_string() };
    io::line(&mut stdout(), &text)?;
    Ok(ExitCode::from(u8::from(output.has_findings())))
}
