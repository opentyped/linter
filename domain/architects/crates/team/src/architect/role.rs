use crate::{
    Subject,
    architect::{After, Clash, Conditions, Defect, Globs, Name, Phase, Sight, Status},
    repository::Repository,
    spec::Spec,
};

/// What one that changes nothing may change.
static NONE: Globs = Globs::NONE;

/// The kind of work an architect does: where architects differ.
#[derive(Debug)]
pub(crate) enum Role {
    /// Changes files, seeing all of the code.
    Author {
        /// The files it may change, as globs.
        changes: Globs,
        /// What it says of being done.
        done: Conditions,
    },
    /// Changes files, reading only some and no code, so that what it makes follows from what is asked.
    BlindAuthor {
        /// The files it may change, as globs.
        changes: Globs,
        /// The files it reads, as globs.
        reads: Globs,
        /// What it says of being done.
        done: Conditions,
    },
    /// Notes what is wrong, on the code.
    Reviewer,
    /// Sums up what the others said, last.
    Summarizer,
}

impl Role {
    /// The one of the architect `name`, who comes `after` others, changes and reads what it says, and says so of being done.
    ///
    /// # Errors
    ///
    /// When what it says does not fit together.
    pub(crate) fn read(
        name: &Name,
        after: &After,
        changes: Globs,
        reads: Globs,
        done: Conditions,
    ) -> Result<Self, Defect> {
        // One that says nothing of files changed, files read or being done notes, or sums up.
        let says_nothing = changes.is_empty() && reads.is_empty() && done.is_empty();
        let contradiction = |clash| Err(Defect::Contradiction(name.clone(), clash));
        match after {
            After::All if says_nothing => Ok(Self::Summarizer),
            After::All => contradiction(Clash::AllAndAuthor),
            After::Named(_) if says_nothing => Ok(Self::Reviewer),
            After::Named(_) if changes.is_empty() => contradiction(Clash::AuthorWithoutWrites),
            After::Named(_) if reads.is_empty() => Ok(Self::Author { changes, done }),
            After::Named(_) => Ok(Self::BlindAuthor { changes, reads, done }),
        }
    }

    /// The part of the team's work it takes.
    pub(crate) const fn phase(&self) -> Phase {
        match self {
            Self::Author { .. } | Self::BlindAuthor { .. } => Phase::Writing,
            Self::Reviewer => Phase::Reviewing,
            Self::Summarizer => Phase::Summing,
        }
    }

    /// How it sees the code.
    pub(crate) fn sight(&self) -> Sight<'_> {
        match self {
            Self::BlindAuthor { reads, .. } => Sight::Files(reads),
            Self::Author { .. } | Self::Reviewer | Self::Summarizer => Sight::Tools,
        }
    }

    /// The files it may change, as globs: none, for one that changes nothing.
    pub(crate) fn changes(&self) -> &Globs {
        match self {
            Self::Author { changes, .. } | Self::BlindAuthor { changes, .. } => changes,
            Self::Reviewer | Self::Summarizer => &NONE,
        }
    }

    /// Whether its work holds, of `subject`, in `repository` and by `spec`: one that changes nothing always holds.
    pub(crate) fn status(
        &self,
        subject: &Subject,
        repository: &Repository,
        spec: Option<&Spec>,
    ) -> Status {
        match self {
            Self::Author { done, .. } | Self::BlindAuthor { done, .. } => {
                done.status(subject, repository, spec)
            }
            Self::Reviewer | Self::Summarizer => Status::Holds,
        }
    }

    /// What the list of the team says of it, when its work is as `status` says.
    pub(crate) const fn state(&self, status: &Status) -> &'static str {
        match (self, status) {
            (Self::Summarizer, _) => "sums up what the others said, last",
            (Self::Reviewer, _) => "says what is wrong",
            (_, Status::Holds) => "holds",
            (_, Status::ToDo(_)) => "to do",
        }
    }

    /// What the architect `name` does with what it finds of `subject`, and what its answer is.
    pub(crate) fn ending(&self, name: &Name, subject: &Subject) -> String {
        let changes = || self.changes().render(subject);
        match self {
            Self::Summarizer => "You change nothing, and note nothing. Your answer is the report: for whoever has not \
                                 seen this code, short, and what you say is in the notes."
                .to_owned(),
            Self::Reviewer => format!(
                "You change nothing. What you find you say with `note`, signed `by` \"{name}\", on the very thing it is \
                 about: what is wrong, why that matters, and how to fix it, in two or three sentences. Whoever works on \
                 that code next reads it there. Say only what you have looked at, and nothing twice: what you noted \
                 here before is forgotten, as you look again.\n\nYour answer, when you are done: how many notes you \
                 left, and the sentences your work ends with."
            ),
            Self::BlindAuthor { .. } => format!(
                "You write {}, and nothing else. Nobody answers questions while you work: where you would have \
                 to ask, decide.\n\nYour answer, when you are done: what you wrote, in a few sentences.",
                changes()
            ),
            Self::Author { .. } => format!(
                "You may change {}, and nothing else. What else should change is a proposal, for the person. \
                 Nobody answers questions while you work: where you would have to ask, take what is easiest to undo, \
                 and say so.\n\nYour answer, when you are done: what you changed, line by line, what you would have \
                 asked, and whether `check` is clean.",
                changes()
            ),
        }
    }
}
