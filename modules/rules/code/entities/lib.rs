//! `entities`: every type here stands for something, and this says for what. One that is not named
//! is a finding, and so is a name that no type has.
//!
//! ```kdl
//! entities {
//!     Wallet "what one person has to spend"
//!     Payment "money on its way from one wallet to another"
//! }
//! ```
//!
//! `kind="class"` asks it of these kinds alone, and `public=#true` of what others can name.

use std::collections::BTreeMap;

use kit::{Config, Kind, Project, Result};

/// What stands for something, when the spec does not say.
const KINDS: [Kind; 6] =
    [Kind::Class, Kind::Struct, Kind::Union, Kind::Interface, Kind::Trait, Kind::Enum];

fn check(config: &Config, project: &Project) -> Result {
    let kinds: Option<String> = config.prop("kind")?;
    let kinds = kinds.map(|kinds| project.kinds(kinds)).transpose()?;
    let public = config.prop::<Option<bool>>("public")?.unwrap_or_default();
    let said = said(config)?;
    let is_meant = |kind: Kind| match &kinds {
        Some(kinds) => word::matches(kinds, kind.word()),
        None => KINDS.contains(&kind),
    };
    let (mut found, mut idle) = (Vec::new(), said.clone());
    for path in &project.sources {
        for node in kit::code::nodes(path) {
            if !is_meant(node.kind) || public && !node.public {
                continue;
            }
            idle.remove(&node.name);
            if !said.contains_key(&node.name) {
                let message = format!("`{}` stands for nothing the spec names", node.name);
                let hint = "say there in a sentence what it is, or make it part of what it serves";
                found.push(kit::finding(path, node.line, message).hint(hint));
            }
        }
    }
    let gone =
        |name: &String| kit::unsaid(format!("names `{name}`, and no type here is called so"));
    found.extend(idle.keys().map(gone));
    Ok(found)
}

/// Each entity, and what it is.
fn said(config: &Config) -> Result<BTreeMap<String, String>> {
    let mut said: BTreeMap<String, String> = BTreeMap::new();
    for one in config.children() {
        let (name, text) = (one.name.clone(), one.word()?);
        let own = word::split(&name);
        // What only says the name again says nothing.
        if text.split_whitespace().all(|it| own.contains(&it.to_lowercase())) {
            return Err(format!("`{name}` does not say what it stands for"));
        }
        if let Some((other, _)) = said.iter().find(|(_, other)| **other == text) {
            return Err(format!("`{name}` and `{other}` stand for the same: they are one"));
        }
        if said.insert(name.clone(), text).is_some() {
            return Err(format!("`{name}` is there twice"));
        }
    }
    if said.is_empty() {
        Err("`entities` takes each type and what it is".to_owned())
    } else {
        Ok(said)
    }
}

kit::rule!(check);
