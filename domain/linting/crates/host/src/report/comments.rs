//! What `linter:allow` comments let off.

use graph::{Allow, File};
use spec::{Name, Rules};

use super::{comment::Comment, fault::Fault, finding::Finding};

/// The `linter:allow` comments of the repository's files.
pub(crate) struct Comments<'a> {
    /// What is wrong with those that let nothing off: they name no rule, a rule arch.spec has
    /// not, or no reason.
    faults: Vec<Fault<'a>>,
    /// The others, in the order of their files and lines.
    comments: Vec<Comment<'a>>,
}

impl<'a> Comments<'a> {
    /// Those of `files`, which name rules of `rules`.
    pub(crate) fn new(files: &'a [File], rules: &Rules) -> Self {
        let mut all = Self { faults: Vec::new(), comments: Vec::new() };
        for (file, allow) in
            files.iter().flat_map(|file| file.allows.iter().map(move |one| (file, one)))
        {
            match wrong(file, allow, rules) {
                Some(fault) => all.faults.push(fault),
                None => all.comments.push(Comment::new(file, allow)),
            }
        }
        all
    }

    /// Lets `finding` off by the first comment that does.
    pub(crate) fn let_off(&mut self, finding: &Finding) -> bool {
        self.comments.iter_mut().any(|comment| comment.let_off(finding))
    }

    /// What is wrong with them, once findings were let off: what is wrong with the form of each,
    /// and the rules each lets off where they find nothing, but those of `unasked`.
    pub(crate) fn faults(self, unasked: &[String]) -> impl Iterator<Item = Fault<'a>> {
        let idle = self.comments.into_iter().filter_map(move |comment| comment.idle(unasked));
        self.faults.into_iter().chain(idle.collect::<Vec<_>>())
    }
}

/// What is wrong with the form of `allow`, a comment of `file`, with `rules` the spec's: then it
/// lets nothing off.
fn wrong<'a>(file: &'a File, allow: &'a Allow, rules: &Rules) -> Option<Fault<'a>> {
    let unknown = allow.rules.iter().find(|name| !rules.contains(&Name::from(name.as_str())));
    if allow.rules.is_empty() {
        Some(Fault::CommentWithoutRule(file, allow))
    } else if let Some(rule) = unknown {
        Some(Fault::CommentUnknownRule(file, allow, rule))
    } else if allow.reason.is_empty() {
        Some(Fault::CommentWithoutReason(file, allow))
    } else {
        None
    }
}
