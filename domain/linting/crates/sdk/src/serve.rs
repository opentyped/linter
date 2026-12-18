use config::Config;

use crate::{Place, Programs, Repository, Verdict, bindings};

/// What a rule that checks with `check` answers the linter for one line on one place: what it found, or why
/// the line cannot be checked. Its own refusal is told as it is; else what the line has that it never read
/// is refused.
///
/// # Errors
///
/// With why the line cannot be checked.
pub fn serve(
    check: fn(&Config, &Place, &Repository, &Programs) -> Verdict,
    request: bindings::Request,
) -> Result<Vec<bindings::Finding>, String> {
    let config: Config =
        serde_json::from_str(&request.config).map_err(|error| error.to_string())?;
    let found = check(&config, &Place::from(request), &Repository::default(), &Programs::told())?;
    // What the rule did not read, it does not know: a setting is never ignored in silence.
    if let Some(refusal) = config.unread() {
        return Err(refusal.to_string());
    }
    Ok(found.into_iter().map(bindings::Finding::from).collect())
}
