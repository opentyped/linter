use std::slice;

use crate::{
    Architect, Refusal,
    architect::{After, Name, Phase},
};

/// The architects who judge a repository, in the order they work.
#[derive(Debug)]
pub(crate) struct Team(Vec<Architect>);

impl Team {
    /// Those of the spec, as it names them, then those of the program whose names it does not give. They work
    /// by phase, those that change files first, those that note next, those that sum up last; within each, after
    /// those of it they wait for, and otherwise as they are given.
    ///
    /// # Errors
    ///
    /// When one comes after a name nobody has, or some wait for each other.
    pub(crate) fn assemble(own: Vec<Architect>, builtin: Vec<Architect>) -> Result<Self, Refusal> {
        let mut given = Self(own);
        let builtin: Vec<Architect> =
            builtin.into_iter().filter(|one| !given.has(&one.name)).collect();
        given.0.extend(builtin);
        given.check_names()?;
        if let Some(edges) =
            given.iter().find_map(|one| given.circle(one, &mut Vec::new(), &mut Vec::new()))
        {
            return Err(Refusal::Circle(edges));
        }
        Ok(given.ordered())
    }

    /// Whether each name one comes after is that of one of them.
    ///
    /// # Errors
    ///
    /// The first that is nobody's, with who comes after it.
    fn check_names(&self) -> Result<(), Refusal> {
        for one in self {
            for after in one.after.names() {
                if !self.has(after) {
                    return Err(Refusal::Unknown { who: one.name.clone(), after: after.clone() });
                }
            }
        }
        Ok(())
    }

    /// The first circle of those that wait for each other, walking from `one` along `path` to those it waits for,
    /// and not again to those `finished`, which are in none: each who waits, and for whom.
    fn circle(
        &self,
        one: &Architect,
        path: &mut Vec<Name>,
        finished: &mut Vec<Name>,
    ) -> Option<Vec<(Name, Name)>> {
        if let Some(at) = path.iter().position(|it| *it == one.name) {
            let ring = &path[at..];
            let next = ring.iter().skip(1).chain([&one.name]);
            return Some(ring.iter().cloned().zip(next.cloned()).collect());
        }
        if finished.contains(&one.name) {
            return None;
        }
        path.push(one.name.clone());
        let found = self
            .find_before(one)
            .into_iter()
            .find_map(|before| self.circle(before, path, finished));
        finished.extend(path.pop());
        found
    }

    /// The same in the order they work: by phase, and within each, again and again the first all of whose
    /// named ones of that phase are taken.
    fn ordered(self) -> Self {
        let (mut all, mut ordered) = (self.0, Vec::new());
        let is_ready = |one: &Architect, left: &[Architect]| {
            !one.after.names().iter().any(|name| left.iter().any(|it| it.name == *name))
        };
        for phase in Phase::ORDER {
            let mut left: Vec<Architect>;
            (left, all) = all.into_iter().partition(|one| one.role.phase() == phase);
            while let Some(next) = left.iter().position(|one| is_ready(one, &left)) {
                ordered.push(left.remove(next));
            }
        }
        Self(ordered)
    }

    /// Whether one is called `name`.
    fn has(&self, name: &Name) -> bool {
        self.iter().any(|one| one.name == *name)
    }

    /// The one called `name`.
    ///
    /// # Errors
    ///
    /// When there is none.
    pub(crate) fn get(&self, name: &Name) -> Result<&Architect, Refusal> {
        self.iter().find(|one| one.name == *name).ok_or_else(|| Refusal::Nobody(name.clone()))
    }

    /// Those `one` comes after: those it names, as it names them; for one after all the others, each that is not,
    /// in their order.
    pub(crate) fn find_before(&self, one: &Architect) -> Vec<&Architect> {
        match &one.after {
            After::All => self.iter().filter(|other| other.after != After::All).collect(),
            After::Named(names) => {
                names.iter().filter_map(|name| self.iter().find(|one| one.name == *name)).collect()
            }
        }
    }

    /// Those of `phase`, in their order.
    pub(crate) fn find_by_phase(&self, phase: Phase) -> impl Iterator<Item = &Architect> {
        self.iter().filter(move |one| one.role.phase() == phase)
    }

    /// Each, in their order.
    pub(crate) fn iter(&self) -> slice::Iter<'_, Architect> {
        self.0.iter()
    }
}

impl<'a> IntoIterator for &'a Team {
    type Item = &'a Architect;
    type IntoIter = slice::Iter<'a, Architect>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::Team;
    use crate::{Architect, Refusal};

    fn one(name: &str, after: &str) -> anyhow::Result<Architect> {
        let text = format!(
            "name: {name}\nabout: x\nafter: [{after}]\nwrites: [arch.spec]\nskills: [a]\ndone: {{ clean: true }}\nbrief: x\n"
        );
        Ok(Architect::read(&text, |name| Ok(format!("all of {name}")))?)
    }

    #[test]
    fn each_comes_after_those_it_waits_for() -> anyhow::Result<()> {
        let all = Team::assemble(vec![one("c", "b")?, one("b", "a")?, one("a", "")?], Vec::new())?;
        assert_eq!(all.iter().map(|one| one.name.to_string()).collect::<Vec<_>>(), ["a", "b", "c"]);
        assert_eq!(
            all.iter().next().map(|one| one.skills[0].to_string()),
            Some("all of a".to_owned())
        );
        let wrong = |own| Team::assemble(own, Vec::new()).err().as_ref().map(Refusal::to_string);
        let circle = wrong(vec![one("a", "b")?, one("b", "a")?]);
        assert_eq!(circle.as_deref(), Some("`a` after `b`, and `b` after `a`"));
        assert!(
            wrong(vec![one("a", "lost")?])
                .is_some_and(|it| it.contains("no architect is called so"))
        );
        Ok(())
    }
}
