use source::Repository;

use crate::{
    Subject,
    architect::{Contradiction, Defect, Globs, Name, Phase, Predecessors, Sight},
    spec::Spec,
    work::{Conditions, Status},
};

/// The kind of work an architect does: where architects differ.
#[derive(Debug)]
pub(crate) enum Role {
    /// Changes files, seeing all of the code.
    Author {
        /// The files it may change, as globs.
        writes: Globs,
        /// What it says of being done.
        done: Conditions,
    },
    /// Changes files, reading only some and no code, so that what it makes follows from what is asked.
    BlindAuthor {
        /// The files it may change, as globs.
        writes: Globs,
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
    /// The one of the architect `name`, who comes after its `predecessors`, writes and reads what it says, and says so of being
    /// done.
    ///
    /// # Errors
    ///
    /// When what it says does not fit together.
    pub(crate) fn read(
        name: &Name,
        predecessors: &Predecessors,
        writes: Globs,
        reads: Globs,
        done: Conditions,
    ) -> Result<Self, Defect> {
        // One that says nothing of files written, files read or being done notes, or sums up.
        let says_nothing = writes.is_empty() && reads.is_empty() && done.is_empty();
        let contradiction = |how| Err(Defect::Contradiction(name.clone(), how));
        match predecessors {
            Predecessors::All if says_nothing => Ok(Self::Summarizer),
            Predecessors::All => contradiction(Contradiction::AllAndAuthor),
            Predecessors::Named(_) if says_nothing => Ok(Self::Reviewer),
            Predecessors::Named(_) if writes.is_empty() => {
                contradiction(Contradiction::AuthorWithoutWrites)
            }
            Predecessors::Named(_) if reads.is_empty() => Ok(Self::Author { writes, done }),
            Predecessors::Named(_) => Ok(Self::BlindAuthor { writes, reads, done }),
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
    pub(crate) const fn writes(&self) -> Option<&Globs> {
        match self {
            Self::Author { writes, .. } | Self::BlindAuthor { writes, .. } => Some(writes),
            Self::Reviewer | Self::Summarizer => None,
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

    /// What the list of the team and the plan say of its work, when that is as `status` says.
    pub(crate) const fn phrase(&self, status: &Status) -> &'static str {
        match (self, status) {
            (Self::Summarizer, _) => "sums up what the others said, last",
            (Self::Reviewer, _) => "says what is wrong",
            (_, Status::Holds) => "holds",
            (_, Status::ToDo(_)) => "to do",
        }
    }
}
