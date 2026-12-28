//! CLI diagnostics for native Clap output and public errors.

use std::{
    io::{self, Write},
    process::ExitCode,
};

use clap::error::{ContextKind, ErrorKind};
use error::Error;

pub(crate) fn parse_error(error: &clap::Error) -> io::Result<ExitCode> {
    if !error.use_stderr() {
        error.print()?;
        return Ok(ExitCode::SUCCESS);
    }
    if json_requested() {
        report(&public_error(error), true)?;
    } else {
        error.print()?;
    }
    Ok(ExitCode::from(2))
}

// Clap returns no partial matches on failure. A later global flag still counts
// until a standalone `--` turns the remaining arguments into data.
fn json_requested() -> bool {
    std::env::args_os().skip(1).take_while(|arg| arg != "--").any(|arg| arg == "--json")
}

fn public_error(error: &clap::Error) -> Error {
    // UnknownArgument stores user input in InvalidArg. Only expose that
    // context when Clap supplies the declared argument name.
    let field = match error.kind() {
        ErrorKind::InvalidValue
        | ErrorKind::ValueValidation
        | ErrorKind::MissingRequiredArgument
        | ErrorKind::ArgumentConflict
        | ErrorKind::NoEquals
        | ErrorKind::TooManyValues
        | ErrorKind::TooFewValues
        | ErrorKind::WrongNumberOfValues => error.get(ContextKind::InvalidArg),
        _ => None,
    };
    let Some(field) = field else {
        return Error::invalid_argument(error.kind().to_string());
    };
    let name = field.to_string();
    let why = error
        .get(ContextKind::ValidValue)
        .map_or_else(|| error.kind().to_string(), |values| format!("Expected {values}"));
    Error::invalid_argument(format!("{name}: {why}")).field(name, why)
}

pub(crate) fn report(public: &Error, json: bool) -> io::Result<()> {
    let mut out = io::stderr().lock();
    if json {
        serde_json::to_writer(&mut out, public)?;
        writeln!(out)
    } else {
        writeln!(out, "error: {public}")
    }
}
