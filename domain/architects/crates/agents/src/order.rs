use anyhow::{Result, bail, ensure};

use crate::{Architect, architect::ALL};

/// `all` in the order they work: each after those it waits for, and else as they are given.
///
/// # Errors
///
/// When one waits for another that is not there, or for itself.
pub fn ordered(mut all: Vec<Architect>) -> Result<Vec<Architect>> {
    for one in all.iter().map(|one| &one.definition) {
        for before in one.after.iter().filter(|before| *before != ALL) {
            let known = all.iter().any(|other| other.definition.name == *before);
            ensure!(known, "`{}` comes after `{before}`, and no architect is called so", one.name);
        }
    }
    let mut ordered: Vec<Architect> = Vec::new();
    while !all.is_empty() {
        let is_before = |name: &String| ordered.iter().any(|one| one.definition.name == *name);
        // Who comes after all the others waits for each of those.
        let others = |one: &Architect| {
            all.iter().all(|other| {
                other.definition.is_last() || other.definition.name == one.definition.name
            })
        };
        let waits = |one: &Architect| {
            let named = one.definition.after.iter().filter(|before| *before != ALL);
            named.into_iter().all(is_before) && (!one.definition.is_last() || others(one))
        };
        let Some(next) = all.iter().position(waits) else {
            let names: Vec<&str> = all.iter().map(|one| one.definition.name.as_str()).collect();
            bail!("each of these waits for another of them: {}", names.join(", "));
        };
        ordered.push(all.remove(next));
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
        assert!(wrong(vec![one("a", "b")?, one("b", "a")?]).contains("waits for another"));
        assert!(wrong(vec![one("a", "lost")?]).contains("no architect is called so"));
        Ok(())
    }
}
