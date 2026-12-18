use anyhow::Result;
use source::engine;
use spec::{Lock, Name};

use crate::{Arch, definitions::definitions};

/// What the rule or language the spec of `arch` calls `name` says of itself, as it was last locked; nothing when
/// it names none.
///
/// # Errors
///
/// When the spec, the lock or what it names does not read.
pub fn describe(arch: &Arch, name: &str) -> Result<Option<String>> {
    let spec = arch.spec()?;
    let modules = arch.modules(arch.read::<Lock>()?.iter().flat_map(Lock::digests));
    if let Some(rule) = spec.rules().get(&Name::from(name)) {
        let wasm = modules.module(rule.source().as_str())?;
        return host::describe(&engine()?, &wasm).map(Some);
    }
    for found in definitions(spec.languages(), &modules) {
        let (_, language) = found?;
        if language.name == name {
            return Ok(Some(language.to_string()));
        }
    }
    Ok(None)
}
