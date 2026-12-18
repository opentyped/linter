use super::{allow::Allow, fault::Fault};
use crate::report::finding::Finding;

/// The `linter:allow` comments of the repository's files that let findings off, in the order
/// of their files and lines.
#[derive(Default)]
pub(crate) struct Allows<'a>(Vec<Allow<'a>>);

impl<'a> Allows<'a> {
    /// Adds `allow`, after those there are.
    pub(crate) fn push(&mut self, allow: Allow<'a>) {
        self.0.push(allow);
    }

    /// Lets `finding` off by the first that does.
    pub(crate) fn let_off(&mut self, finding: &Finding) -> bool {
        self.0.iter_mut().any(|allow| allow.let_off(finding))
    }

    /// The rules each lets off where they find nothing, once findings were let off, but those
    /// of `unasked`.
    pub(crate) fn idle(&self, unasked: &[String]) -> Vec<Fault<'a>> {
        self.0.iter().filter_map(|allow| allow.idle(unasked)).collect()
    }
}
