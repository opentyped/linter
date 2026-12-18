use crate::{
    Condition, Defect, Name, Status, Subject, Template,
    architect::{Phase, Sight, Waits},
    outside::{Repository, Spec},
};

/// The kind of work an architect does: where architects differ.
#[derive(Debug)]
pub(crate) enum Role {
    /// Changes files, seeing all of the code.
    Author {
        /// The files it may change, as globs.
        changes: Vec<Template>,
        /// What it says of being done.
        done: Vec<Condition>,
    },
    /// Changes files, reading only some and no code, so that what it makes follows from what is asked.
    BlindAuthor {
        /// The files it may change, as globs.
        changes: Vec<Template>,
        /// The files it reads, as globs.
        reads: Vec<Template>,
        /// What it says of being done.
        done: Vec<Condition>,
    },
    /// Notes what is wrong, on the code.
    Reviewer,
    /// Sums up what the others said, last.
    Summarizer,
}

impl Role {
    /// The one of the architect `name`, who `waits`, changes and reads what it says, and says so of being done.
    ///
    /// # Errors
    ///
    /// When what it says does not fit together.
    pub(crate) fn read(
        name: &Name,
        waits: &Waits,
        changes: Vec<Template>,
        reads: Vec<Template>,
        done: Vec<Condition>,
    ) -> Result<Self, Defect> {
        // One that says nothing of files changed, files read or being done notes, or sums up.
        let says_nothing = changes.is_empty() && reads.is_empty() && done.is_empty();
        let contradiction = |why: &str| Err(Defect::Contradiction(format!("`{name}` {why}")));
        match waits {
            Waits::All if says_nothing => Ok(Self::Summarizer),
            Waits::All => contradiction(
                "sums up what the others said, and changes, reads or says when it is done",
            ),
            Waits::On(_) if says_nothing => Ok(Self::Reviewer),
            Waits::On(_) if changes.is_empty() => {
                contradiction("changes nothing, and reads only some files or says when it is done")
            }
            Waits::On(_) if reads.is_empty() => Ok(Self::Author { changes, done }),
            Waits::On(_) => Ok(Self::BlindAuthor { changes, reads, done }),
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
    pub(crate) fn changes(&self) -> &[Template] {
        match self {
            Self::Author { changes, .. } | Self::BlindAuthor { changes, .. } => changes,
            Self::Reviewer | Self::Summarizer => &[],
        }
    }

    /// Whether its work holds, of `subject`, in `repository` and by `spec`: one that changes nothing always holds.
    pub(crate) fn status(
        &self,
        subject: &Subject,
        repository: &Repository,
        spec: Option<&Spec>,
    ) -> Status {
        let done = match self {
            Self::Author { done, .. } | Self::BlindAuthor { done, .. } => done.as_slice(),
            Self::Reviewer | Self::Summarizer => &[],
        };
        done.iter().filter_map(|it| it.lack(subject, repository, spec)).collect()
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
        let changes = || {
            let changes = self.changes().iter().map(|it| format!("`{}`", it.render(subject)));
            changes.collect::<Vec<_>>().join(", ")
        };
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
