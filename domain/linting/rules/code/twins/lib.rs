//! `twins`: find types that share at least the configured number of fields or enum members.
//!
//! ```kdl
//! twins fields=4 members=5
//! ```
//!
//! Set `fields`, `members` or both. Each threshold applies independently across all selected source
//! files outside tests. Fields match by name and declared type. Untyped fields are skipped. Enum
//! members match by name. Each distinct match counts once per pair of types, even across variants.
//! Merge the types or extract their common fields into a shared type.

use std::collections::{BTreeMap, BTreeSet};

use sdk::{
    Context, Declaration, Finding, Verdict,
    declaration::{Id, Kind},
};

fn check(ctx: &Context) -> Verdict {
    let Context { setting, area, repository, .. } = ctx;
    let fields: Option<usize> = setting.property("fields")?;
    let members: Option<usize> = setting.property("members")?;
    if fields.or(members).is_none() {
        return Err("`twins` takes fields=, members= or both".into());
    }
    let declarations: Vec<Declaration> =
        area.sources.iter().flat_map(|path| repository.code(path).declarations()).collect();
    let types: BTreeMap<Id, &Declaration> =
        declarations.iter().map(|declaration| (declaration.id, declaration)).collect();
    let fields = fields.map(|least| twins(&types, Kind::Field, least));
    let members = members.map(|least| twins(&types, Kind::EnumMember, least));
    Ok(fields.into_iter().chain(members).flatten().collect())
}

/// The types that share `least` or more of their parts of `kind`.
fn twins(types: &BTreeMap<Id, &Declaration>, kind: Kind, least: usize) -> Vec<Finding> {
    // Several variants of one enum may have the same: that is one thing it has.
    let mut owners: BTreeMap<(&str, Option<&str>), BTreeSet<Id>> = BTreeMap::new();
    for part in types.values().filter(|declaration| declaration.symbol.kind == kind) {
        // A field without a type says too little to be the same as another.
        let said = kind != Kind::Field || part.signature.returns.is_some();
        if let Some(of) = part.signature.owner.filter(|_| said) {
            owners
                .entry((&part.symbol.name, part.signature.returns.as_deref()))
                .or_default()
                .insert(of);
        }
    }
    let mut common: BTreeMap<(Id, Id), usize> = BTreeMap::new();
    for owners in owners.values() {
        let mut remaining = owners.iter();
        while let Some(&one) = remaining.next() {
            for &other in remaining.clone() {
                *common.entry((one, other)).or_default() += 1;
            }
        }
    }
    let twins = common.into_iter().filter(|(_, count)| *count >= least);
    let tell = |((one, other), count): ((Id, Id), usize)| {
        let (one, other) = (types[&one], types[&other]);
        let parts = if kind == Kind::Field { "fields" } else { "members" };
        let message = format!(
            "`{}` has {count} {parts} of `{}` in {}",
            other.symbol.name, one.symbol.name, one.symbol.path
        );
        Finding::at(&other.symbol.path, other.span.first, message)
            .hint("keep one, or put what they share in a type both have")
    };
    twins.map(tell).collect()
}

sdk::rule!(check);
