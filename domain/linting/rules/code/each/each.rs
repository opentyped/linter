// linter:allow-file cycles -- an `each` expects things, and one of them is another `each`
use sdk::{Config, Declaration, Finding, Kind, Place, Project, Refusal};

use crate::{
    expect::Expect,
    select::{Asked, Select},
};

/// What every declaration of a kind has to be.
pub(crate) struct Each {
    pub(crate) select: Select,
    expects: Vec<Expect>,
    /// What to do about it, in the spec's words.
    hint: Option<String>,
}

impl Each {
    pub(crate) fn read(config: &Config, place: &Place, project: &Project) -> Result<Self, Refusal> {
        Self::of(config, place, project, Select::read(config, place, project)?)
    }

    /// The same, inside another.
    pub(crate) fn inner(
        config: &Config,
        place: &Place,
        project: &Project,
    ) -> Result<Self, Refusal> {
        Self::of(config, place, project, Select::inner(config, place, project)?)
    }

    fn of(
        config: &Config,
        place: &Place,
        project: &Project,
        (select, asked): (Select, Asked),
    ) -> Result<Self, Refusal> {
        let Asked { min, max, hint } = asked;
        if min.or(max).is_some() {
            return Err("`each` looks at every one; `has` counts them".into());
        }
        let expects = config
            .children()
            .iter()
            .map(|one| Expect::read(one, place, project))
            .collect::<Result<Vec<_>, Refusal>>()?;
        if expects.is_empty() {
            return Err(format!("`{}` expects nothing of what it finds", config.name).into());
        }
        Ok(Self { select, expects, hint })
    }

    /// Whether it counts, or asks for, something of `kind`.
    pub(crate) fn counts(&self, kind: Kind) -> bool {
        self.expects.iter().any(|expect| match expect {
            Expect::Has { select, .. } => select.kinds.has(kind),
            Expect::Each(each) => each.counts(kind),
            _ => false,
        })
    }

    /// Checks `declaration` of `project`, when it is one of these, in the file called `file`.
    pub(crate) fn look(
        &self,
        project: &Project,
        (file, declaration): (&str, &Declaration),
        found: &mut Vec<Finding>,
    ) {
        if !self.select.is(declaration, file, None) {
            return;
        }
        for expect in &self.expects {
            if let Expect::Each(each) = expect {
                for inner in project.members(declaration) {
                    each.look(project, (file, &inner), found);
                }
                continue;
            }
            found.extend(expect.fails(project, file, declaration).map(|message| {
                let hint = expect.hint().or(self.hint.as_ref()).cloned();
                Finding::at(&declaration.symbol.path, declaration.span.first, message).hinted(hint)
            }));
        }
    }
}
