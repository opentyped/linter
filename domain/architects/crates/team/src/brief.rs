use std::{fmt, path};

use crate::{
    Architect, Refusal, Subject, Team,
    architect::{Name, Phase, Role, Sight},
    repository::Repository,
    spec::Spec,
    work::Status,
};

/// All that one architect is told, in the order it is told: who it is and what it is to do, how it sees the code,
/// its subject, how it ends, what is still missing, and its skills.
pub(crate) struct Brief<'a> {
    /// Who is told.
    architect: &'a Architect,
    /// What it judges.
    subject: &'a Subject,
    /// Whether its work holds, of its subject.
    status: Status,
    /// Where the repository is.
    root: &'a path::Path,
}

impl<'a> Brief<'a> {
    /// What the architect `name` of `team` is told of `subject`, in `repository` and by `spec`.
    ///
    /// # Errors
    ///
    /// When nobody is called so, or while one it comes after does not hold.
    pub(crate) fn of(
        team: &'a Team,
        name: &Name,
        subject: &'a Subject,
        repository: &'a Repository,
        spec: Option<&Spec>,
    ) -> Result<Self, Refusal> {
        let one = team.get(name)?;
        let status = |one: &Architect| one.role.status(subject, repository, spec);
        for before in team.find_before(one) {
            if let Status::ToDo(lacks) = status(before) {
                return Err(Refusal::NotYet(before.name.clone(), lacks));
            }
        }
        Ok(Self { architect: one, subject, status: status(one), root: repository.root() })
    }

    /// Who it is, what it is for, and what it is to do.
    fn heading(&self) -> String {
        let one = self.architect;
        let task = one.task.render(self.subject);
        format!("# {}\n\n{}\n\n{}", one.name, one.about, task.trim())
    }

    /// How it sees the code: with the tools, or only some files.
    fn sight(&self) -> String {
        let root = self.root.display();
        match self.architect.role.sight() {
            Sight::Tools => format!(
                "The repository is at `{root}`: give that as `directory` to each tool. You work with the tools of \
                 the MCP server `linter`, all of them. Read the code with them, and with nothing else: they know \
                 what is declared where, what uses what, and what the spec says."
            ),
            Sight::Files(reads) => format!(
                "You do not look at the code: what you make is to follow from what is asked, and not from what \
                 there is. Of the repository at `{root}` you read {}, and nothing else; you use no tool of the MCP \
                 server `linter`, and no other way to see the code.",
                reads.render(self.subject)
            ),
        }
    }

    /// What it judges, when that is a directory: one that sees with the tools may look around it.
    fn scope(&self) -> Option<String> {
        let Subject::Directory(path) = self.subject else { return None };
        let around = match self.architect.role.sight() {
            Sight::Tools => " Look anywhere else that helps you understand it.",
            Sight::Files(_) => "",
        };
        Some(format!("Your subject is what is in `{path}`: judge that.{around}"))
    }

    /// What it does with what it finds, and what its answer is.
    fn ending(&self) -> String {
        let (name, subject) = (&self.architect.name, self.subject);
        match &self.architect.role {
            Role::Summarizer => "You change nothing, and note nothing. Your answer is the report: for whoever has not \
                                 seen this code, short, and what you say is in the notes."
                .to_owned(),
            Role::Reviewer => format!(
                "You change nothing. What you find you say with `note`, signed `by` \"{name}\", on the very thing it is \
                 about: what is wrong, why that matters, and how to fix it, in two or three sentences. Whoever works on \
                 that code next reads it there. Say only what you have looked at, and nothing twice: what you noted \
                 here before is forgotten, as you look again.\n\nYour answer, when you are done: how many notes you \
                 left, and the sentences your work ends with."
            ),
            Role::BlindAuthor { writes, .. } => format!(
                "You write {}, and nothing else. Nobody answers questions while you work: where you would have \
                 to ask, decide.\n\nYour answer, when you are done: what you wrote, in a few sentences.",
                writes.render(subject)
            ),
            Role::Author { writes, .. } => format!(
                "You may change {}, and nothing else. What else should change is a proposal, for the person. \
                 Nobody answers questions while you work: where you would have to ask, take what is easiest to undo, \
                 and say so.\n\nYour answer, when you are done: what you changed, line by line, what you would have \
                 asked, and whether `check` is clean.",
                writes.render(subject)
            ),
        }
    }

    /// What is still missing: nothing, for one that changes nothing.
    fn missing(&self) -> Option<String> {
        match &self.status {
            Status::ToDo(lacks) => {
                let lacks: Vec<String> = lacks.iter().map(ToString::to_string).collect();
                Some(format!(
                    "The linter says when it is done. Until then:\n\n- {}",
                    lacks.join("\n- ")
                ))
            }
            Status::Holds if self.architect.role.phase() == Phase::Writing => Some(
                "It is done, as far as the linter can tell: look whether it still is right."
                    .to_owned(),
            ),
            Status::Holds => None,
        }
    }
}

/// Each part, apart from the next.
impl fmt::Display for Brief<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut parts = vec![self.heading(), self.sight()];
        parts.extend(self.scope());
        parts.push(self.ending());
        parts.extend(self.missing());
        parts.extend(self.architect.skills.iter().map(ToString::to_string));
        f.write_str(&parts.join("\n\n"))
    }
}
