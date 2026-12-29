use sdk::{Area, Declaration, Finding, Refusal, Repository, Setting, declaration::Kind};

use crate::{expect::Expect, select::Select};

/// What every declaration of a kind has to be.
pub(crate) struct Requirement {
    pub(crate) select: Select,
    expects: Vec<Expect>,
    /// What each declaration directly inside one has to be: an `each` inside this one.
    members: Vec<Self>,
    /// What to do about it, in the spec's words.
    hint: Option<String>,
}

impl Requirement {
    pub(crate) fn read(
        setting: &Setting,
        area: &Area,
        repository: &Repository,
    ) -> Result<Self, Refusal> {
        Self::of(setting, area, repository, Select::read(setting, area, repository)?)
    }

    /// The same, inside another.
    pub(crate) fn inner(
        setting: &Setting,
        area: &Area,
        repository: &Repository,
    ) -> Result<Self, Refusal> {
        Self::of(setting, area, repository, Select::inner(setting, area, repository)?)
    }

    fn of(
        setting: &Setting,
        area: &Area,
        repository: &Repository,
        select: Select,
    ) -> Result<Self, Refusal> {
        let (min, max): (Option<usize>, Option<usize>) =
            (setting.property("min")?, setting.property("max")?);
        if min.or(max).is_some() {
            return Err("`each` looks at every one; `has` counts them".into());
        }
        let hint = setting.property("hint")?;
        let (mut expects, mut members) = (Vec::new(), Vec::new());
        for one in setting.inside() {
            if one.name() == "each" {
                members.push(Self::inner(one, area, repository)?);
            } else {
                expects.push(Expect::read(one, area, repository)?);
            }
        }
        if expects.is_empty() && members.is_empty() {
            return Err(format!("`{}` expects nothing of what it finds", setting.name()).into());
        }
        Ok(Self { select, expects, members, hint })
    }

    /// Whether it counts, or asks for, something of `kind`.
    pub(crate) fn counts(&self, kind: Kind) -> bool {
        let has = |expect: &Expect| matches!(expect, Expect::Has { select, .. } if select.kinds.has(kind));
        self.expects.iter().any(has) || self.members.iter().any(|member| member.counts(kind))
    }

    /// Checks `declaration`, when it is one of these, in the file called `file` of `repository`.
    pub(crate) fn look(
        &self,
        repository: &Repository,
        (file, declaration): (&str, &Declaration),
        within: Option<&Declaration>,
        found: &mut Vec<Finding>,
    ) {
        if !self.select.is(declaration, file, within) {
            return;
        }
        for expect in &self.expects {
            found.extend(expect.fails(repository, file, declaration).map(|message| {
                let hint = expect.hint().or(self.hint.as_ref()).cloned();
                Finding::at(&declaration.symbol.path, declaration.span.first, message).hinted(hint)
            }));
        }
        for member in &self.members {
            for inner in repository.members(declaration) {
                member.look(repository, (file, &inner), Some(declaration), found);
            }
        }
    }
}
