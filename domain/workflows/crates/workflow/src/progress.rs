//! Requested transitions differ from stored states. Only trusted adapters can select approval.
use anyhow::{Result, ensure};
use error::Error;

/// A requested checklist update. Pending is a stored state, never a request.
#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    utoipa::ToSchema,
    strum::EnumString,
    strum::AsRefStr,
    strum::VariantNames,
)]
#[serde(rename_all = "lowercase")]
#[strum(serialize_all = "lowercase")]
pub enum Progress {
    /// Claim a task.
    Active,
    /// Record completion evidence.
    Done,
    /// Explain why an optional task does not apply.
    Skipped,
    /// Record the blocker.
    Blocked,
}

impl Progress {
    /// Valid CLI arguments. The current assignment can restrict this list.
    pub const NAMES: &'static [&'static str] = <Self as strum::VariantNames>::VARIANTS;
}

/// Selected by the adapter, never deserialized from user input.
#[derive(Clone, Copy)]
pub enum Update<'a> {
    /// MCP or ordinary CLI progress. Cannot grant approval.
    Mark(&'a str),
    /// One final contribution to a run document. Cannot grant approval.
    Submit,
    /// The trusted local UI may complete the current approval task.
    LocalMark(&'a str),
    /// The CLI explicitly confirmed a proposal. Invalid on ordinary tasks.
    Approve,
}

impl Update<'_> {
    pub(crate) fn validate(self, note: &str, example: &str) -> Result<Progress> {
        let status = match self {
            Self::Mark(text) | Self::LocalMark(text) => {
                text.parse::<Progress>().map_err(|cause| {
                    Error::invalid_argument("use active, blocked, done or skipped")
                        .field("status", "expected active, blocked, done or skipped")
                        .caused_by(cause)
                })?
            }
            Self::Approve | Self::Submit => Progress::Done,
        };
        ensure!(
            status == Progress::Active || !note.trim().is_empty(),
            Error::invalid_argument("provide evidence, a blocker or a skip reason in note")
                .field("note", "required unless active")
        );
        ensure!(
            note.trim().is_empty() || !text::same_ignoring_whitespace(note, example),
            Error::invalid_argument("the worked example cannot serve as evidence for this run")
                .field("note", "give the observed result, blocker or skip reason")
        );
        Ok(status)
    }
}

pub(super) fn require_decision(note: &str) -> Result<()> {
    let mut lines = note.trim().lines();
    for label in ["Decision:", "Action:", "Next:"] {
        let detail = lines.next().and_then(|line| line.trim().strip_prefix(label));
        ensure!(
            detail.is_some_and(|text| !text.trim().is_empty()),
            Error::invalid_argument(format!(
                "missing {label} give three lines starting with Decision:, Action: and Next:"
            ))
            .at("note")
        );
    }
    ensure!(lines.next().is_none(), Error::invalid_argument("use one line per entry").at("note"));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Run, bootstrap::Bootstrap};
    use serde_json::json;

    #[test]
    fn advertised_progress_matches_ordinary_updates() -> Result<()> {
        let catalog = Bootstrap::seed()?;
        for name in ["start_new", "refactor"] {
            let mut run = Run::start(&catalog, name, "verify".into(), "full".into())?;
            run.items.truncate(1);
            for task in [
                "design/approval",
                "design/interview",
                "change/goal",
                "describe/scope",
                "evaluate/compliance",
            ] {
                run.items[0].task.id = task.into();
                run.items[0].operation = None;
                for state in ["pending", "blocked", "active"] {
                    run.items[0].status = state.into();
                    verify(&run)?;
                }
            }
        }
        Ok(())
    }

    fn verify(run: &Run) -> Result<()> {
        let marks = run.marks();
        let before = json!(run);
        let brief = run.brief();
        let advertised =
            if run.awaiting_approval() { &brief["marks"] } else { &brief["next"]["statuses"] };
        assert_eq!(advertised, &json!(marks));
        for &name in Progress::NAMES {
            let mut copy: Run = serde_json::from_value(before.clone())?;
            let outcome = copy.mark(1, Update::Mark(name), "evidence".into(), |_, _| Ok(()));
            assert_eq!(outcome.is_ok(), marks.iter().any(|p| p.as_ref() == name), "{name}");
            if outcome.is_err() {
                assert_eq!(json!(copy), before);
            }
        }
        Ok(())
    }
}
