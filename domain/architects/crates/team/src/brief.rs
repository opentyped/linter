use std::{fmt, path};

use crate::{
    Architect, Subject,
    architect::{Phase, Status},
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

/// Each part, apart from the next.
impl fmt::Display for Brief<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { architect: one, subject, status, root } = self;
        let task = one.task.render(subject);
        let mut parts = vec![format!("# {}\n\n{}\n\n{}", one.name, one.purpose, task.trim())];
        let sight = one.role.sight();
        parts.push(sight.describe(subject, root));
        if let Subject::Directory(path) = subject {
            parts.push(sight.subject(path));
        }
        parts.push(one.role.ending(&one.name, subject));
        match status {
            Status::ToDo(lacks) => {
                let lacks: Vec<String> = lacks.iter().map(ToString::to_string).collect();
                parts.push(format!(
                    "The linter says when it is done. Until then:\n\n- {}",
                    lacks.join("\n- ")
                ));
            }
            Status::Holds if one.role.phase() == Phase::Writing => parts.push(
                "It is done, as far as the linter can tell: look whether it still is right."
                    .to_owned(),
            ),
            Status::Holds => {}
        }
        parts.extend(one.skills.iter().map(ToString::to_string));
        f.write_str(&parts.join("\n\n"))
    }
}
