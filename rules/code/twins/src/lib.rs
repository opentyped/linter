//! `twins`: two types with so much in common that they are one, written twice.
//!
//! ```kdl
//! twins fields=4 members=5
//! ```
//!
//! A field is the same when its name and its type are, a member of an enum when its name is.

use std::collections::{BTreeMap, HashMap};

use kit::{Config, Finding, Kind, Node, Project, Result, Rule};
use serde::Deserialize;

struct Twins;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Props {
    /// How many fields in common are too many.
    fields: Option<usize>,
    /// How many members of an enum are.
    members: Option<usize>,
}

impl Rule for Twins {
    fn check(config: &Config, project: &Project) -> Result {
        let Props { fields, members } = config.props()?;
        if fields.or(members).is_none() {
            return Err("`twins` takes fields=, members= or both".to_owned());
        }
        let nodes: Vec<Node> =
            project.sources.iter().flat_map(|path| project.nodes(path)).collect();
        let fields = fields.map(|least| twins(&nodes, Kind::Field, least));
        let members = members.map(|least| twins(&nodes, Kind::EnumMember, least));
        Ok(fields.into_iter().chain(members).flatten().collect())
    }
}

/// The types that share `least` or more of their parts of `kind`.
fn twins(nodes: &[Node], kind: Kind, least: usize) -> Vec<Finding> {
    let types: HashMap<u32, &Node> = nodes.iter().map(|node| (node.id, node)).collect();
    let mut owners: HashMap<(&str, Option<&str>), Vec<u32>> = HashMap::new();
    for part in nodes.iter().filter(|node| node.kind == kind) {
        // A field without a type says too little to be the same as another.
        let said = kind != Kind::Field || part.returns.is_some();
        if let Some(of) = part.parent.filter(|_| said) {
            owners.entry((&part.name, part.returns.as_deref())).or_default().push(of);
        }
    }
    let mut common: BTreeMap<(u32, u32), usize> = BTreeMap::new();
    for owners in owners.values() {
        for (at, one) in owners.iter().enumerate() {
            owners[at + 1..]
                .iter()
                .for_each(|other| *common.entry((*one, *other)).or_default() += 1);
        }
    }
    let twins = common.into_iter().filter(|(pair, count)| pair.0 != pair.1 && *count >= least);
    let tell = |((one, other), count): ((u32, u32), usize)| {
        let (one, other) = (types[&one], types[&other]);
        let parts = if kind == Kind::Field { "fields" } else { "members" };
        let message =
            format!("`{}` has {count} {parts} of `{}` in {}", other.name, one.name, one.path);
        let hint = Some("keep one, or put what they share in a type both have".to_owned());
        Finding { hint, ..kit::finding(&other.path, other.line, message) }
    };
    twins.map(tell).collect()
}

kit::rule!(Twins);
