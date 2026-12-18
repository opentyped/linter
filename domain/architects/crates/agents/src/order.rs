use anyhow::{Result, bail, ensure};

use crate::{Architect, architect::ALL};

/// Those of `all` that `one` waits for: those it names, and for one after all the others, each of those.
fn awaited<'a>(one: &Architect, all: &'a [Architect]) -> Vec<&'a Architect> {
    if one.definition.is_last() {
        return all.iter().filter(|other| !other.definition.is_last()).collect();
    }
    let named = one.definition.after.iter();
    named.filter_map(|name| all.iter().find(|other| other.definition.name == *name)).collect()
}

/// The first circle of those that wait for each other, walking from `one` along `path`: each who waits, and for whom.
fn circle<'a>(
    one: &'a Architect,
    all: &'a [Architect],
    path: &mut Vec<&'a Architect>,
) -> Option<Vec<(&'a str, &'a str)>> {
    let name = |one: &'a Architect| one.definition.name.as_str();
    if let Some(at) = path.iter().position(|it| name(it) == name(one)) {
        let ring = &path[at..];
        let next = ring.iter().skip(1).copied().chain([one]);
        return Some(ring.iter().zip(next).map(|(a, b)| (name(a), name(b))).collect());
    }
    path.push(one);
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
pub fn ordered(all: Vec<Architect>) -> Result<Vec<Architect>> {
    for one in all.iter().map(|one| &one.definition) {
        for before in one.after.iter().filter(|before| *before != ALL) {
            let known = all.iter().any(|other| other.definition.name == *before);
            ensure!(known, "`{}` comes after `{before}`, and no architect is called so", one.name);
        }
    }
    if let Some(ring) = all.iter().find_map(|one| circle(one, &all, &mut Vec::new())) {
        let edges: Vec<String> = ring.iter().map(|(a, b)| format!("`{a}` after `{b}`")).collect();
        match edges.split_last() {
            Some((last, [])) => bail!("{last}"),
            Some((last, rest)) => bail!("{}, and {last}", rest.join(", ")),
            None => {}
        }
    }
    // Ready is who waits for none of those of its phase that are left.
    let is_ready = |one: &Architect, left: &[Architect]| {
        let waits = |name: &String| left.iter().any(|it| it.definition.name == *name);
        !one.definition.after.iter().any(waits)
    };
    let mut ordered = Vec::new();
    let mut all = all;
    for now in 0..3 {
        let mut left: Vec<Architect>;
        (left, all) = all.into_iter().partition(|one| one.definition.phase() == now);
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
        Architect::parse(&text, |name| Ok(format!("all of {name}")))
    }

    #[test]
    fn each_comes_after_those_it_waits_for() -> anyhow::Result<()> {
        let all = ordered(vec![one("c", "b")?, one("b", "a")?, one("a", "")?])?;
        assert_eq!(
            all.iter().map(|one| &*one.definition.name).collect::<Vec<_>>(),
            ["a", "b", "c"]
        );
        assert!(all[0].may_write("arch.spec") && !all[0].may_write("src/a/b.rs"));
        assert_eq!(all[0].knows[0].text, "all of a");
        let wrong = |all| ordered(all).err().map(|error| error.to_string()).unwrap_or_default();
        assert_eq!(wrong(vec![one("a", "b")?, one("b", "a")?]), "`a` after `b`, and `b` after `a`");
        assert!(wrong(vec![one("a", "lost")?]).contains("no architect is called so"));
        Ok(())
    }
}
