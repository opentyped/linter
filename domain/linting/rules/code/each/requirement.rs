// linter:allow-file cycles -- an `each` expects things, and one of them is another `each`
use sdk::{Declaration, Finding, Place, Refusal, Repository, Setting, declaration::Kind};

use crate::{
    expect::Expect,
    select::{Asked, Select},
};

/// What every declaration of a kind has to be.
pub(crate) struct Requirement {
    pub(crate) select: Select,
    expects: Vec<Expect>,
    /// What to do about it, in the spec's words.
    hint: Option<String>,
}

impl Requirement {
    pub(crate) fn read(
        setting: &Setting,
        place: &Place,
        repository: &Repository,
    ) -> Result<Self, Refusal> {
        Self::of(setting, place, repository, Select::read(setting, place, repository)?)
    }

    /// The same, inside another.
    pub(crate) fn inner(
        setting: &Setting,
        place: &Place,
        repository: &Repository,
    ) -> Result<Self, Refusal> {
        Self::of(setting, place, repository, Select::inner(setting, place, repository)?)
    }

    fn of(
        setting: &Setting,
        place: &Place,
        repository: &Repository,
        (select, asked): (Select, Asked),
    ) -> Result<Self, Refusal> {
        let Asked { min, max, hint } = asked;
        if min.or(max).is_some() {
            return Err("`each` looks at every one; `has` counts them".into());
        }
        let expects = setting
            .inside()
            .iter()
            .map(|one| Expect::read(one, place, repository))
            .collect::<Result<Vec<_>, Refusal>>()?;
        if expects.is_empty() {
            return Err(format!("`{}` expects nothing of what it finds", setting.name()).into());
        }
        Ok(Self { select, expects, hint })
    }

    /// Whether it counts, or asks for, something of `kind`.
    pub(crate) fn counts(&self, kind: Kind) -> bool {
        self.expects.iter().any(|expect| match expect {
            Expect::Has { select, .. } => select.kinds.has(kind),
            Expect::Requirement(inner) => inner.counts(kind),
            _ => false,
        })
    }

    /// Checks `declaration`, when it is one of these, in the file called `file` of `repository`.
    pub(crate) fn look(
        &self,
        repository: &Repository,
        (file, declaration): (&str, &Declaration),
        found: &mut Vec<Finding>,
    ) {
        if !self.select.is(declaration, file, None) {
            return;
        }
        for expect in &self.expects {
            if let Expect::Requirement(each) = expect {
                for inner in repository.members(declaration) {
                    each.look(repository, (file, &inner), found);
                }
                continue;
            }
            found.extend(expect.fails(repository, file, declaration).map(|message| {
                let hint = expect.hint().or(self.hint.as_ref()).cloned();
                Finding::at(&declaration.symbol.path, declaration.span.first, message).hinted(hint)
            }));
        }
    }
}
