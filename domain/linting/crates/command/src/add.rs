use std::{
    collections::BTreeSet,
    fmt::{self, Display, Formatter},
};

use anyhow::Result;
use arch::{Arch, catalog::Catalog};
use serde::Serialize;
use spec::{Name, Spec};

use crate::lock;

/// Added declarations and the checks that still need configuration.
#[derive(Debug, Serialize)]
pub struct Addition {
    /// Newly declared languages and rules.
    added: Vec<String>,
    /// Whether the spec still has a matching lock.
    locked: bool,
    /// Rules used without a declaration.
    lacking: BTreeSet<String>,
    /// Newly declared rules that no check runs.
    idle: Vec<String>,
}

/// Add the requested declarations. Refresh the lock only if it matched before the edit.
///
/// # Errors
///
/// Report unavailable entries, conflicts, invalid specs and write or lock failures.
pub(crate) fn add(arch: &mut Arch, names: &[String]) -> Result<Addition> {
    let catalog = Catalog::released()?;
    let locked = arch.locked()?.is_ok();
    let added = arch.add(&catalog, names)?.iter().map(|entry| entry.name.clone()).collect();
    if locked {
        lock::relock(arch)?;
    }
    Ok(Addition::of(added, locked, &arch.text().parse().map_err(arch::invalid_spec)?))
}

impl Addition {
    /// Compare the declarations with checks in the resulting spec.
    fn of(added: Vec<String>, locked: bool, spec: &Spec) -> Self {
        let lacking = spec.undeclared().map(|check| check.rule().to_string()).collect();
        let idle = |name: &&String| {
            let name = Name::from(name.as_str());
            spec.rules().get(&name).is_some()
                && !spec.checks().iter().any(|check| *check.rule() == name)
        };
        let idle = added.iter().filter(idle).cloned().collect();
        Self { added, locked, lacking, idle }
    }

    /// Resolve missing rules before asking the user to lock the spec.
    fn hint(&self) -> Option<String> {
        if !self.lacking.is_empty() {
            let lacking: Vec<&str> = self.lacking.iter().map(String::as_str).collect();
            return Some(format!("Add missing rules with `stopslop add {}`.", lacking.join(" ")));
        }
        (!self.locked).then(|| "After reviewing the spec, run `stopslop lock`.".to_owned())
    }
}

impl Display for Addition {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        if self.added.is_empty() {
            f.write_str("All requested entries are already in stopslop.spec.")?;
        } else {
            write!(f, "Added {} to stopslop.spec.", self.added.join(", "))?;
        }
        if !self.idle.is_empty() {
            let idle = self.idle.join(" ");
            write!(
                f,
                "\nNo checks use {} yet. Run `stopslop describe {idle}` for examples.",
                self.idle.join(", ")
            )?;
        }
        if let Some(hint) = self.hint() {
            write!(f, "\n{hint}")?;
        }
        Ok(())
    }
}
