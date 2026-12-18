use std::{
    collections::BTreeSet,
    fmt::{self, Display, Formatter},
};

use anyhow::{Context as _, Result};
use arch::{Arch, Catalog};
use serde::Serialize;
use spec::{Draft, Name};

use crate::lock;

/// What `add` did to a spec: the names it added, and what is left to do.
#[derive(Debug, Serialize)]
pub struct Addition {
    /// What it names now and did not before.
    added: Vec<String>,
    /// Whether it is locked. One that was changed before this is not: that is for who changed it.
    locked: bool,
    /// The rules it uses, and still does not name.
    lacking: BTreeSet<String>,
    /// Those it names now, and has no line of: they look at nothing yet.
    idle: Vec<String>,
}

/// Has the spec of `arch` name each of `names` of the release: all of them, or none. It is locked again only when
/// it was. What it did.
///
/// # Errors
///
/// When there is no release, it has no such name, or the spec does not read with them.
pub(crate) fn add(arch: &mut Arch, names: &[String]) -> Result<Addition> {
    let catalog = Catalog::released()?;
    let entry = |name: &String| {
        catalog.get(name).with_context(|| format!("no rule or language is called `{name}`"))
    };
    let entries = names.iter().map(entry).collect::<Result<Vec<_>>>()?;
    let locked = arch.locked().is_ok();
    let new = arch::add(arch, &entries)?;
    if locked {
        lock::relock(arch)?;
    }
    let added = names.iter().zip(new).filter(|(_, new)| *new);
    let added = added.map(|(name, _)| name.clone()).collect();
    Ok(Addition::of(added, locked, &arch.text().parse()?))
}

impl Addition {
    /// That `added` were named in `spec`, which is `locked` or not: what it still lacks, and which of them it
    /// has no line of.
    fn of(added: Vec<String>, locked: bool, spec: &Draft) -> Self {
        let lacking = spec.undeclared().map(|check| check.rule().to_string()).collect();
        // A rule no line uses looks at nothing yet.
        let idle = |name: &&String| {
            let name = Name::from(name.as_str());
            spec.rules().get(&name).is_some()
                && !spec.checks().iter().any(|check| *check.rule() == name)
        };
        let idle = added.iter().filter(idle).cloned().collect();
        Self { added, locked, lacking, idle }
    }

    /// What is to be done next: name what it lacks, or else lock it, when it is not.
    fn next(&self) -> Option<String> {
        if !self.lacking.is_empty() {
            let lacking: Vec<&str> = self.lacking.iter().map(String::as_str).collect();
            return Some(format!(
                "it uses others it does not name: linter add {}",
                lacking.join(" ")
            ));
        }
        (!self.locked).then(|| "it is not locked, as it was changed before: linter lock".to_owned())
    }
}

/// What it named, and what is to be done next, a line each.
impl Display for Addition {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        let mut says: Vec<String> =
            self.added.iter().map(|name| format!("arch.spec names `{name}` now")).collect();
        if self.added.is_empty() {
            says.push("arch.spec names that already".to_owned());
        }
        if !self.idle.is_empty() {
            let idle = self.idle.join(" ");
            says.push(format!("no line uses it yet, and how one does: linter describe {idle}"));
        }
        says.extend(self.next());
        f.write_str(&says.join("\n"))
    }
}
