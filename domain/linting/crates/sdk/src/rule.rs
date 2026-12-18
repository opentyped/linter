use config::{Config, doc};

use crate::{
    Place, Programs, Repository, Verdict,
    bindings::{Finding, Request},
};

/// How a rule checks one line of the spec on one place.
pub type Check = fn(&Config, &Place, &Repository, &Programs) -> Verdict;

/// A rule: a program that checks one line of the spec on one place. What [`rule!`](crate::rule) makes of a
/// check.
#[derive(Clone, Copy, Debug)]
pub struct Rule {
    /// Its source, whose first comment says what it is.
    source: &'static str,
    check: Check,
}

impl Rule {
    /// The rule of `source` that checks with `check`.
    #[must_use]
    pub const fn new(source: &'static str, check: Check) -> Self {
        Self { source, check }
    }

    /// What it is and how a spec says it, as the `//!` lines its source begins with say.
    #[must_use]
    pub fn describe(&self) -> String {
        doc(self.source)
    }

    /// What it answers the linter for one line on one place: what it found, or why the line cannot be checked.
    ///
    /// # Errors
    ///
    /// With why the line cannot be checked.
    pub fn serve(&self, request: Request) -> Result<Vec<Finding>, String> {
        Ok(self.judge(request)?.into_iter().map(Finding::from).collect())
    }

    /// Its verdict: its own refusal as it is, or else, of what the line has that it never read, the first.
    fn judge(&self, request: Request) -> Verdict {
        let config: Config =
            serde_json::from_str(&request.config).map_err(|error| error.to_string())?;
        let found = (self.check)(
            &config,
            &Place::from(request),
            &Repository::default(),
            &Programs::told(),
        )?;
        // What the rule did not read, it does not know: a setting is never ignored in silence.
        config.unread().map_or(Ok(found), |refusal| Err(refusal.into()))
    }
}
