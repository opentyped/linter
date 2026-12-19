mod builtin;
mod flaw;

use std::slice;

use anyhow::Result;
use download::Cache;
use pathfinding::prelude::{bfs_loop, strongly_connected_components};
use strum::IntoEnumIterator as _;

pub(crate) use flaw::Flaw;

use crate::{
    Architect, Refusal,
    architect::{self, Name, Phase, Predecessors},
    spec::Spec,
};

/// The architects who judge a repository, in the order they work.
#[derive(Debug)]
pub struct Team(Vec<Architect>);

impl Team {
    /// That of the repository `directory` is in, as the spec found from there gives it. Downloads are kept in
    /// `cache`.
    ///
    /// # Errors
    ///
    /// When it cannot be formed, or the spec does not read.
    pub fn open(directory: &std::path::Path, cache: &Cache) -> Result<Self> {
        Ok(Self::of(Spec::find(directory, cache)?.as_ref())?)
    }

    /// That `spec` gives: those it names, then those of the program; without a spec, those of the program.
    ///
    /// # Errors
    ///
    /// When one of them is refused, or their order.
    pub(crate) fn of(spec: Option<&Spec>) -> Result<Self, Flaw> {
        let named = spec.map_or(Ok(Vec::new()), Self::named)?;
        Self::assemble(named, builtin::architects()?)
    }

    /// Those `spec` names, as it names them, each read from its file, with its skills beside the directory of it.
    ///
    /// # Errors
    ///
    /// When the file of one is refused, or two have one name.
    fn named(spec: &Spec) -> Result<Vec<Architect>, Flaw> {
        let mut named: Vec<Architect> = Vec::new();
        for path in spec.architects() {
            let invalid = |defect| Flaw::Invalid(path.clone(), defect);
            let text =
                spec.read(path).map_err(|error| invalid(architect::Defect::Unreadable(error)))?;
            let one = Architect::read(&text, |name| spec.skill(path, name)).map_err(invalid)?;
            if named.iter().any(|other| other.name == one.name) {
                return Err(invalid(architect::Defect::Taken(one.name)));
            }
            named.push(one);
        }
        Ok(named)
    }

    /// Those of the spec, as it names them, then those of the program whose names it does not give. They work
    /// by phase, those that change files first, those that note next, those that sum up last; within each, after
    /// those of it they wait for, and otherwise as they are given.
    ///
    /// # Errors
    ///
    /// When one comes after a name nobody has, or some wait for each other.
    fn assemble(named: Vec<Architect>, builtin: Vec<Architect>) -> Result<Self, Flaw> {
        let mut given = Self(named);
        let builtin: Vec<Architect> =
            builtin.into_iter().filter(|one| !given.names().any(|it| *it == one.name)).collect();
        given.0.extend(builtin);
        for one in &given {
            let predecessors = one.predecessors.names();
            let unknown = predecessors.iter().find(|it| !given.names().any(|known| known == *it));
            if let Some(predecessor) = unknown {
                return Err(Flaw::Unknown {
                    who: one.name.clone(),
                    predecessor: predecessor.clone(),
                });
            }
        }
        if let Some(edges) = given.circle() {
            return Err(Flaw::Circle(edges));
        }
        Ok(given.ordered())
    }

    /// A circle of those that wait for each other, if some do: the shortest from the first of them in their order
    /// back to it, each who waits, and for whom.
    fn circle(&self) -> Option<Vec<(Name, Name)>> {
        let names: Vec<&Name> = self.names().collect();
        let next = |name: &&Name| {
            let one = self.0.iter().filter(|one| one.name == **name);
            one.flat_map(|one| self.find_before(one)).map(|before| &before.name).collect::<Vec<_>>()
        };
        // Those that wait for each other are a knot of several; one alone is in a circle when it waits for itself.
        let knots = strongly_connected_components(&names, next);
        let waits =
            |knot: &Vec<&Name>| knot.len() > 1 || knot.iter().any(|it| next(it).contains(it));
        let circled: Vec<&Name> = knots.into_iter().filter(waits).flatten().collect();
        let first = names.into_iter().find(|name| circled.contains(name))?;
        // It ends where it starts.
        let way = bfs_loop(&first, next)?;
        Some(
            way.iter()
                .zip(way.iter().skip(1))
                .map(|(who, after)| ((*who).clone(), (*after).clone()))
                .collect(),
        )
    }

    /// The same in the order they work: by phase, and within each, again and again the first all of whose
    /// named ones of that phase are taken.
    fn ordered(self) -> Self {
        let (mut all, mut ordered) = (self.0, Vec::new());
        let is_ready = |one: &Architect, left: &[Architect]| {
            !one.predecessors.names().iter().any(|name| left.iter().any(|it| it.name == *name))
        };
        for phase in Phase::iter() {
            let mut left: Vec<Architect>;
            (left, all) = all.into_iter().partition(|one| one.role.phase() == phase);
            while let Some(next) = left.iter().position(|one| is_ready(one, &left)) {
                ordered.push(left.remove(next));
            }
        }
        Self(ordered)
    }

    /// The one called `name`.
    ///
    /// # Errors
    ///
    /// When there is none.
    pub(crate) fn get(&self, name: &Name) -> Result<&Architect, Refusal> {
        self.0.iter().find(|one| one.name == *name).ok_or_else(|| Refusal::Nobody(name.clone()))
    }

    /// Those `one` comes after: those it names, as it names them; for one after all the others, each that is not,
    /// in their order.
    pub(crate) fn find_before(&self, one: &Architect) -> Vec<&Architect> {
        match &one.predecessors {
            Predecessors::All => {
                self.0.iter().filter(|other| other.predecessors != Predecessors::All).collect()
            }
            Predecessors::Named(names) => names
                .iter()
                .filter_map(|name| self.0.iter().find(|one| one.name == *name))
                .collect(),
        }
    }

    /// Those of `phase`, in their order.
    pub(crate) fn find_by_phase(&self, phase: Phase) -> impl Iterator<Item = &Architect> {
        self.0.iter().filter(move |one| one.role.phase() == phase)
    }

    /// Each, in their order.
    pub(crate) fn iter(&self) -> slice::Iter<'_, Architect> {
        self.0.iter()
    }

    /// Their names, in their order: what they noted is shown so.
    pub fn names(&self) -> impl Iterator<Item = &Name> {
        self.0.iter().map(|one| &one.name)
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
    use super::{Flaw, Team};
    use crate::Architect;

    fn one(name: &str, after: &str) -> anyhow::Result<Architect> {
        let text = format!(
            "name: {name}\nabout: x\nafter: [{after}]\nwrites: [arch.spec]\nskills: [a]\ndone: {{ clean: true }}\nbrief: x\n"
        );
        Ok(Architect::read(&text, |name| Ok(format!("all of {name}")))?)
    }

    #[test]
    fn each_comes_after_those_it_waits_for() -> anyhow::Result<()> {
        let all = Team::assemble(vec![one("c", "b")?, one("b", "a")?, one("a", "")?], Vec::new())?;
        assert_eq!(all.names().map(ToString::to_string).collect::<Vec<_>>(), ["a", "b", "c"]);
        assert_eq!(all.0.first().map(|one| one.skills[0].to_string()), Some("all of a".to_owned()));
        let wrong = |own| Team::assemble(own, Vec::new()).err().as_ref().map(Flaw::to_string);
        let circle = wrong(vec![one("a", "b")?, one("b", "a")?]);
        assert_eq!(circle.as_deref(), Some("`a` after `b`, and `b` after `a`"));
        let itself = wrong(vec![one("a", "a")?]);
        assert_eq!(itself.as_deref(), Some("`a` after `a`"));
        // `a` waits on `b`, and `b` and `c` for each other: a circle, of those who wait, and only of them.
        let knot = wrong(vec![one("a", "b")?, one("b", "c")?, one("c", "b")?]);
        assert_eq!(knot.as_deref(), Some("`b` after `c`, and `c` after `b`"));
        assert!(
            wrong(vec![one("a", "lost")?])
                .is_some_and(|it| it.contains("no architect is called so"))
        );
        Ok(())
    }

    #[test]
    fn each_phase_keeps_its_architects() -> anyhow::Result<()> {
        let said = |text: &str| Architect::read(text, |name| Ok(name.to_owned()));
        let sums = said("name: s\nabout: x\nafter: [\"*\"]\nbrief: x\n")?;
        let notes = said("name: r\nabout: x\nafter: [a]\nbrief: x\n")?;
        let all = Team::assemble(vec![sums, notes, one("a", "")?], Vec::new())?;
        assert_eq!(all.names().map(ToString::to_string).collect::<Vec<_>>(), ["a", "r", "s"]);
        Ok(())
    }
}
