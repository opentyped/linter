//! `cohesive`: flag structs and classes with two or more independent groups of methods and fields.
//!
//! ```kdl
//! cohesive
//! ```
//!
//! Methods belong to the same group if they share a field or one mentions the other, even
//! indirectly. Names anywhere in a method’s lines count, including comments. A group needs at least
//! two methods and two fields, or at least three methods and one field. A getter and setter for one
//! field alone do not qualify.
//!
//! The check skips tests, methods that return the enclosing type and methods in trait
//! implementations. Use `but="constructor|__init__"` to exclude other methods by name. Use
//! `path="**/*.rs"` to avoid languages such as JavaScript where the parser cannot identify every
//! field. Consider giving each group its own type.

use std::collections::{BTreeMap, BTreeSet};

use sdk::{
    Context, Declaration, Filter, Finding, Path, Refusal, Repository, Verdict,
    declaration::{Id, Kind},
    name::Bearer,
};

fn check(ctx: &Context) -> Verdict {
    let Context { setting, area, repository, .. } = ctx;
    let but: Option<String> = setting.property("but")?;
    let path: Option<String> = setting.property("path")?;
    let filter = Filter::from(path);
    let mut found = filter.faults(&area.sources);
    for path in filter.select(&area.sources) {
        let declarations = repository.code(path).declarations();
        for declaration in declarations
            .iter()
            .filter(|declaration| matches!(declaration.symbol.kind, Kind::Struct | Kind::Class))
        {
            repository.code(path).says_each(Kind::Field)?;
            let groups = groups(repository, declaration, but.as_deref())?;
            if groups.len() < 2 {
                continue;
            }
            let parts: Vec<String> = groups.iter().map(Group::says).collect();
            let message = format!(
                "`{}` is {} types: {}",
                declaration.symbol.name,
                parts.len(),
                parts.join("; ")
            );
            found.push(
                Finding::at(path, declaration.span.first, message)
                    .hint("give each a type, named for what it is, and let one have the other"),
            );
        }
    }
    Ok(found)
}

/// Functions that hang together, and the fields they do by.
#[derive(Default)]
struct Group {
    functions: BTreeSet<String>,
    fields: BTreeSet<String>,
}

impl Group {
    /// Whether it could be a type: what only shows and sets one field is that field.
    fn is_one(&self) -> bool {
        let (functions, fields) = (self.functions.len(), self.fields.len());
        functions > 2 && fields > 0 || functions > 1 && fields > 1
    }

    /// `groups` and it, one with those it shares a function or a field with.
    fn joined(mut self, groups: Vec<Self>) -> Vec<Self> {
        let touches = |other: &Self| {
            !other.functions.is_disjoint(&self.functions) || !other.fields.is_disjoint(&self.fields)
        };
        let (near, mut far): (Vec<Self>, Vec<Self>) = groups.into_iter().partition(touches);
        for other in near {
            self.functions.extend(other.functions);
            self.fields.extend(other.fields);
        }
        far.push(self);
        far
    }

    fn says(&self) -> String {
        let list = |names: &BTreeSet<String>| {
            names.iter().map(|name| format!("`{name}`")).collect::<Vec<_>>().join(", ")
        };
        format!("{} with {}", list(&self.functions), list(&self.fields))
    }
}

/// The groups the functions of `declaration` are in, of those that make one.
fn groups(
    repository: &Repository,
    declaration: &Declaration,
    but: Option<&str>,
) -> Result<Vec<Group>, Refusal> {
    let inside = repository.members(declaration);
    let names = |kind: Kind| inside.iter().filter(move |one| one.symbol.kind == kind);
    let fields: BTreeSet<&str> = names(Kind::Field).map(|one| one.symbol.name.as_str()).collect();
    let makes = |one: &Declaration| {
        one.signature.makes.as_ref().is_some_and(|it| it.name == declaration.symbol.name)
    };
    let left = |one: &Declaration| but.is_some_and(|but| one.symbol.name.is_named(but));
    // What is written for a trait is in an `impl` of it.
    let given: BTreeSet<Id> = inside
        .iter()
        .filter(|one| one.symbol.kind == Kind::Impl && !one.signature.implements.is_empty())
        .map(|one| one.id)
        .collect();
    let is_given = |one: &Declaration| one.parent.is_some_and(|parent| given.contains(&parent));
    let own = names(Kind::Method).filter(|one| !makes(one) && !left(one) && !is_given(one));
    let own: Vec<&Declaration> = own.collect();
    let called: BTreeSet<&str> = own.iter().map(|one| one.symbol.name.as_str()).collect();
    let mut texts: BTreeMap<&Path, Option<String>> = BTreeMap::new();
    let mut groups: Vec<Group> = Vec::new();
    for one in &own {
        if !texts.contains_key(&one.symbol.path) {
            texts.insert(&one.symbol.path, repository.file(&one.symbol.path).text()?);
        }
        let Some(Some(text)) = texts.get(&one.symbol.path) else { continue };
        let lines = text.lines().skip(one.span.first.index()).take(one.span.lines as usize);
        let words =
            lines.flat_map(|line| line.split(|it: char| !it.is_alphanumeric() && it != '_'));
        let words: BTreeSet<&str> = words.collect();
        let mut group = Group::default();
        group.functions.extend(words.intersection(&called).map(|name| (*name).to_owned()));
        group.functions.insert(one.symbol.name.clone());
        group.fields.extend(words.intersection(&fields).map(|name| (*name).to_owned()));
        groups = group.joined(groups);
    }
    groups.retain(Group::is_one);
    Ok(groups)
}

sdk::rule!(check);
