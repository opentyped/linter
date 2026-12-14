use contract::Config;

use crate::{
    bindings::{Finding, Request, opentyped::linter::process::Output},
    project::Project,
};

/// Findings, or what is wrong with the configuration.
pub type Result<T = Vec<Finding>> = std::result::Result<T, String>;

/// One rule.
pub trait Rule {
    /// What is wrong in `project`, as `config` says it should be.
    ///
    /// # Errors
    ///
    /// When `config` does not make sense: said once, not per file.
    fn check(config: &Config, project: &Project) -> Result;
}

/// Something wrong in `path`.
#[must_use]
pub fn finding(path: &str, line: impl Into<Option<u32>>, message: String) -> Finding {
    Finding { path: path.to_owned(), line: line.into(), message, hint: None }
}

/// That the spec allows `what` here, and nothing needs it: an allowance is as small as it can
/// be, or it lets in what nobody decided on.
#[must_use]
pub fn idle(what: &str) -> Finding {
    let hint = Some("remove it: it can come back with what needs it".to_owned());
    let message = format!("allows `{what}`, which nothing here needs");
    Finding { hint, ..finding("arch.spec", None, message) }
}

/// That a formatter would write `path` otherwise; `command` has it do so.
#[must_use]
pub fn unformatted(path: &str, command: String) -> Finding {
    Finding { hint: Some(command), ..finding(path, None, "is not formatted".to_owned()) }
}

/// That `command` did not work in `directory`: what it was to find is not known, so it must
/// not pass.
#[must_use]
pub fn failed(directory: &str, command: &str, output: &Output) -> Finding {
    const ENOUGH: usize = 20;
    let said = if output.stderr.trim().is_empty() { &output.stdout } else { &output.stderr };
    let said = said.trim().lines().take(ENOUGH).collect::<Vec<_>>().join("\n");
    let message = format!("`{command}` ended with status {}:\n{said}", output.status);
    finding(directory, None, message)
}

/// Runs `R` on what the linter sent: what [`rule!`] exports.
///
/// # Errors
///
/// When the configuration does not make sense.
#[doc(hidden)]
pub fn run<R: Rule>(request: Request) -> Result {
    let config: Config =
        serde_json::from_str(&request.config).map_err(|error| error.to_string())?;
    let found = R::check(&config, &Project::from(request))?;
    // What the rule did not read, it does not know: a setting is never ignored in silence.
    config.spent()?;
    Ok(found)
}
