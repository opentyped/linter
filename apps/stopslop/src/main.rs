//! Start the requested interface and keep terminal output out of the web server.
mod api;
mod cli;

use cli::{Arguments, Entry};
use std::process::ExitCode;
use toolbox::activity::{Journal, Origin, Target};

fn main() -> ExitCode {
    let _logs = toolbox::activity::init();
    let (Arguments { directory, json, entry }, command) = match cli::parse() {
        Ok(request) => request,
        Err(error) => return cli::usage(&error),
    };
    let managed = matches!(entry, Entry::Ui { managed: true, .. });
    let status = match &entry {
        Entry::Terminal(action) => action.failure_status(),
        _ => 2,
    };
    let result: error::Result<ExitCode> = match entry {
        Entry::Terminal(action) if action.records_activity() => {
            Journal::new(Origin::Cli).record(&directory, &command, |target| {
                action.run(&directory, json, target).map_err(error::Error::from)
            })
        }
        Entry::Terminal(action) => {
            action.run(&directory, json, &mut Target::default()).map_err(error::Error::from)
        }
        Entry::Openapi => cli::schema(&api::openapi()).map_err(error::Error::from),
        Entry::Ui { port, managed } => {
            api::serve(&directory, port, managed, |address| cli::announce(address, json))
                .map(|()| ExitCode::SUCCESS)
                .map_err(error::Error::from)
        }
    };
    result.unwrap_or_else(|error| {
        // A managed launch sends a single JSON record over stdout to MCP.
        if managed && json {
            cli::fail(std::io::stdout().lock(), &error, json, status)
        } else {
            cli::fail(std::io::stderr().lock(), &error, json, status)
        }
    })
}
