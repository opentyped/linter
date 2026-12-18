//! `cohesive`: a type is one thing: its functions hang together. Where some share no field with the
//! others, and neither name the other, it is several types in one.
//!
//! ```kdl
//! cohesive
//! ```
//!
//! What makes one, and what it has for a trait, belongs to all of it and is left out; so is a
//! function that names none of its fields, and a pair that shows and sets one. `but="constructor|__init__"` leaves out others by name.
//! `path="**/*.rs"` asks only of files there: where a language does not say each field there is, as JavaScript,
//! nobody can tell.
//! What names another is meant widely, anywhere in its lines: what is found does hold apart.

use std::collections::{BTreeMap, BTreeSet};

use sdk::{
    Config, Declaration, Filter, Finding, Id, Kind, Path, Place, Project, Refusal, Selection,
    Verdict,
};

fn check(config: &Config, place: &Place, project: &Project) -> Verdict {
    let but: Option<String> = config.prop("but")?;
    let path: Option<String> = config.prop("path")?;
    let Selection { paths, findings: mut found } = Filter::from(path).select(&place.code);
    let files = paths.iter().map(|path| project.file(path));
    for file in files {
        let nodes = project.code(file.path).declarations();
        for node in
            nodes.iter().filter(|node| matches!(node.symbol.kind, Kind::Struct | Kind::Class))
        {
            project.code(file.path).says_each(Kind::Field)?;
            let groups = groups(project, node, but.as_deref())?;
            if groups.len() < 2 {
                continue;
            }
            let parts: Vec<String> = groups.iter().map(Group::says).collect();
            let message =
                format!("`{}` is {} types: {}", node.symbol.name, parts.len(), parts.join("; "));
            found.push(
                Finding::at(file.path, node.span.first, message)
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

    fn says(&self) -> String {
        let list = |names: &BTreeSet<String>| {
            names.iter().map(|name| format!("`{name}`")).collect::<Vec<_>>().join(", ")
        };
        format!("{} with {}", list(&self.functions), list(&self.fields))
    }
}

/// The groups the functions of `node` are in, of those that make one.
fn groups(project: &Project, node: &Declaration, but: Option<&str>) -> Result<Vec<Group>, Refusal> {
    let inside = project.members(node);
    let names = |kind: Kind| inside.iter().filter(move |one| one.symbol.kind == kind);
    let fields: BTreeSet<&str> = names(Kind::Field).map(|one| one.symbol.name.as_str()).collect();
    let makes = |one: &Declaration| {
        one.signature.makes.as_ref().is_some_and(|it| it.name == node.symbol.name)
    };
    let left = |one: &Declaration| but.is_some_and(|but| word::matches(but, &one.symbol.name));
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
            texts.insert(&one.symbol.path, project.file(&one.symbol.path).text()?);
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
        let touches = |other: &Group| {
            !other.functions.is_disjoint(&group.functions)
                || !other.fields.is_disjoint(&group.fields)
        };
        let (near, far): (Vec<Group>, Vec<Group>) = groups.into_iter().partition(touches);
        for other in near {
            group.functions.extend(other.functions);
            group.fields.extend(other.fields);
        }
        groups = far;
        groups.push(group);
    }
    groups.retain(Group::is_one);
    Ok(groups)
}

sdk::rule!(check);
