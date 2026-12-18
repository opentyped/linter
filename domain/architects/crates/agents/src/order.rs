use crate::{
    Architect, Name, Refusal,
    architect::{Phase, Waits},
};

/// Those of `all` that `one` waits for: those it names, and for one after all the others, each of those.
fn awaited<'a>(one: &Architect, all: &'a [Architect]) -> Vec<&'a Architect> {
    if one.waits == Waits::All {
        return all.iter().filter(|other| other.waits != Waits::All).collect();
    }
    let named = one.waits.names().iter();
    named.filter_map(|name| all.iter().find(|other| other.name == *name)).collect()
}

/// The first circle of those that wait for each other, walking from `one` along `path`: each who waits, and for whom.
fn circle(one: &Architect, all: &[Architect], path: &mut Vec<Name>) -> Option<Vec<(Name, Name)>> {
    let name = &one.name;
    if let Some(at) = path.iter().position(|it| it == name) {
        let ring = &path[at..];
        let next = ring.iter().skip(1).chain([name]);
        return Some(ring.iter().cloned().zip(next.cloned()).collect());
    }
    path.push(name.clone());
    let found = awaited(one, all).into_iter().find_map(|before| circle(before, all, path));
    path.pop();
    found
}

/// `all` in the order they work: those that change files, those that note, and those that sum up; within each,
/// after those of it they wait for, and else as they are given.
///
/// # Errors
///
/// When one waits for another that is not there, or they wait for each other.
pub(crate) fn ordered(all: Vec<Architect>) -> Result<Vec<Architect>, Refusal> {
    let known = |name: &Name| all.iter().any(|other| other.name == *name);
    let unknown = |one: &Architect| one.waits.names().iter().find(|name| !known(name)).cloned();
    let unknown = all.iter().find_map(|one| Some((one.name.clone(), unknown(one)?)));
    if let Some((who, after)) = unknown {
        return Err(Refusal::Unknown { who, after });
    }
    if let Some(edges) = all.iter().find_map(|one| circle(one, &all, &mut Vec::new())) {
        return Err(Refusal::Circle(edges));
    }
    // Ready is who waits for none of those of its phase that are left.
    let is_ready = |one: &Architect, left: &[Architect]| {
        let waits = |name: &Name| left.iter().any(|it| it.name == *name);
        !one.waits.names().iter().any(waits)
    };
    let mut ordered = Vec::new();
    let mut all = all;
    for now in Phase::ORDER {
        let mut left: Vec<Architect>;
        (left, all) = all.into_iter().partition(|one| one.role.phase() == now);
        while let Some(next) = left.iter().position(|one| is_ready(one, &left)) {
            ordered.push(left.remove(next));
        }
    }
    Ok(ordered)
}

#[cfg(test)]
mod tests {
    use super::ordered;
    use crate::Architect;

    fn one(name: &str, after: &str) -> anyhow::Result<Architect> {
        let text = format!(
            "name: {name}\nabout: x\nafter: [{after}]\nwrites: [arch.spec]\nskills: [a]\ndone: {{ clean: true }}\nbrief: x\n"
        );
        Ok(Architect::read(&text, |name| Ok(format!("all of {name}")))?)
    }

    #[test]
    fn each_comes_after_those_it_waits_for() -> anyhow::Result<()> {
        let all = ordered(vec![one("c", "b")?, one("b", "a")?, one("a", "")?])?;
        assert_eq!(all.iter().map(|one| one.name.to_string()).collect::<Vec<_>>(), ["a", "b", "c"]);
        assert_eq!(all[0].skills[0].to_string(), "all of a");
        let wrong = |all| ordered(all).err().map(|error| error.to_string()).unwrap_or_default();
        assert_eq!(wrong(vec![one("a", "b")?, one("b", "a")?]), "`a` after `b`, and `b` after `a`");
        assert!(wrong(vec![one("a", "lost")?]).contains("no architect is called so"));
        Ok(())
    }
}
