use std::{fmt, path};

use crate::{
    Architect, Subject,
    architect::{Phase, Sight},
    done::Status,
};

/// All that one architect is told, in the order it is told: who it is and what it is to do, how it sees the code,
/// its subject, how it ends, what is still missing, and its skills.
pub(crate) struct Brief<'a> {
    /// Who is told.
    pub(crate) architect: &'a Architect,
    /// What it judges.
    pub(crate) subject: &'a Subject,
    /// Whether its work holds, of its subject.
    pub(crate) status: Status,
    /// Where the repository is.
    pub(crate) root: &'a path::Path,
}

impl Brief<'_> {
    /// What it is told of its subject, when that is a directory: one that sees the code may look around it.
    fn subject(&self) -> Option<String> {
        let Subject::Directory(path) = self.subject else { return None };
        let around = match self.architect.role.sight() {
            Sight::Tools => " Look anywhere else that helps you understand it.",
            Sight::Files(_) => "",
        };
        Some(format!("Your subject is what is in `{path}`: judge that.{around}"))
    }

    /// What it is told of what is still missing: nothing, for one that changes nothing.
    fn status(&self) -> Option<String> {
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
        let Self { architect: one, subject, root, .. } = self;
        let task = one.task.render(subject);
        let mut parts = vec![format!("# {}\n\n{}\n\n{}", one.name, one.about, task.trim())];
        parts.push(one.role.sight().describe(subject, root));
        parts.extend(self.subject());
        parts.push(one.role.ending(&one.name, subject));
        parts.extend(self.status());
        parts.extend(one.skills.iter().map(ToString::to_string));
        f.write_str(&parts.join("\n\n"))
    }
}
