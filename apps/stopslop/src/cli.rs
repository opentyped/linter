//! Terminal commands, global options and exit conventions.
mod annotations;
mod docs;
mod project;
mod search;
mod workflow;

use std::{
    io::{Write, stderr, stdout},
    path::{Path, PathBuf},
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
use toolbox::activity::Target;

#[derive(Parser)]
#[command(version, about)]
pub(super) struct Arguments {
    /// A directory of the repository.
    #[arg(long, short = 'C', default_value = ".", global = true)]
    pub directory: PathBuf,
    /// Print JSON.
    #[arg(long, global = true)]
    pub json: bool,
    #[command(subcommand)]
    pub entry: Entry,
}

#[derive(Subcommand)]
pub(super) enum Entry {
    #[command(flatten)]
    Terminal(Task),
    /// Print the UI server `OpenAPI` document without opening a project.
    Openapi,
    /// Serve the local management UI.
    Ui {
        /// Local port. Use 0 to choose a free port automatically.
        #[arg(long, default_value_t = 0)]
        port: u16,
        #[arg(long, hide = true)]
        managed: bool,
    },
}

#[derive(Subcommand)]
pub(super) enum Task {
    #[command(flatten)]
    Command(Command),
    /// Initialize .stopslop with bundled definitions and ignore only local runtime data.
    Init,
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
}
pub(super) fn parse() -> Result<(Arguments, String), clap::Error> {
    let matches = Arguments::command().try_get_matches()?;
    let mut names = Vec::new();
    let mut branch: &ArgMatches = &matches;
    while let Some((name, rest)) = branch.subcommand() {
        names.push(name);
        branch = rest;
    }
    Ok((Arguments::from_arg_matches(&matches)?, names.join(" ")))
}

pub(super) fn usage(error: &clap::Error) -> ExitCode {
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

pub(super) fn fail(mut out: impl Write, error: &Error, json: bool, status: u8) -> ExitCode {
    let written = if json {
        serde_json::to_writer(&mut out, error).is_ok() && writeln!(out).is_ok()
    } else {
        writeln!(out, "error: {error}").is_ok()
    };
    ExitCode::from(if written { status } else { 2 })
}

pub(super) fn announce(address: &store::ui::Address, json: bool) -> Result<()> {
    let value = if json { serde_json::to_string(address)? } else { address.url().to_owned() };
    io::line(&mut stdout(), &value)?;
    Ok(())
}

pub(super) fn schema(document: &utoipa::openapi::OpenApi) -> Result<ExitCode> {
    io::line(&mut stdout(), &serde_json::to_string_pretty(document)?)?;
    Ok(ExitCode::SUCCESS)
}

impl Task {
    pub(super) const fn failure_status(&self) -> u8 {
        if matches!(self, Self::Search(_)) { 1 } else { 2 }
    }
    pub(super) const fn records_activity(&self) -> bool {
        // Polls by the editor would otherwise populate the log indefinitely.
        !matches!(self, Self::Annotations(toolbox::Annotations::Read { .. }))
    }
    pub(super) fn run(self, directory: &Path, json: bool, link: &mut Target) -> Result<ExitCode> {
        match self {
            Self::Command(command) => {
                let output = command
                    .run(directory, &Cache::locate()?)
                    .map_err(|error| ::workflow::guide_setup(directory, error))?;
                let text =
                    if json { serde_json::to_string_pretty(&output)? } else { output.to_string() };
                io::line(&mut stdout(), &text)?;
                Ok(ExitCode::from(u8::from(output.has_findings())))
            }
            Self::Init => project::init(directory, json).map(|()| ExitCode::SUCCESS),
            Self::Search(search) => search.run(directory, json).map(|()| ExitCode::SUCCESS),
            Self::Docs(action) => {
                docs::run(action, directory, json, link).map(|()| ExitCode::SUCCESS)
            }
            Self::Annotations(action) => {
                annotations::run(action, directory, json).map(|()| ExitCode::SUCCESS)
            }
            Self::Workflow(workflow) => workflow.run(directory, json, link),
        }
    }
}
