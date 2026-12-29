//! What a file imports: each path its text names, and what its match selects beside them.

use position::Spans;
use tree_sitter::Node;

use super::{Declarations, Match, Matches};
use crate::{
    DeclarationId, Definition, Import,
    definition::{Capture, ModuleSystem, modules::Naming},
    text::{Text, point},
    unit::{
        Location, Name,
        import::{Binding, ImportSource, Items},
        piece::Shape,
    },
};

/// What `text` imports, in the order `matches` capture it, in `declarations`, read as
/// `definition` writes imports; `test_code` is what is test code.
pub(crate) fn imports(
    definition: &Definition,
    text: Text,
    matches: &Matches,
    declarations: &Declarations,
    test_code: &Spans,
) -> Vec<Import> {
    let comments = matches.captured(Capture::Shape(Shape::Comment));
    let code = text.without_comments(comments.map(|(_, node)| node));
    let text = Text { text: &code };
    let all = matches.captured(Capture::Import);
    all.flat_map(|found| import(definition, text, found, declarations, test_code)).collect()
}

/// What the import `one` captures as `node` names, groups spread: `a.{b => _, _}` is all of `a`
/// but `b`.
fn import(
    definition: &Definition,
    text: Text,
    (one, node): (&Match, Node),
    declarations: &Declarations,
    test_code: &Spans,
) -> Vec<Import> {
    let modules = &definition.modules;
    let (out, read): (Vec<_>, Vec<_>) =
        Specifier::read(definition, text, node).into_iter().partition(|one| {
            one.alias.as_ref().is_some_and(|name| modules.spelling.all.contains(name))
        });
    let selection = Selection::of(modules, text, one, &out);
    let declaration = declarations.around(node);
    let path = Location::new(point(node), node.end_byte());
    let selected = one.get(Capture::Name).map(|name| Location::new(point(name), name.end_byte()));
    let import = |specifier: Specifier| Import {
        declaration,
        source: ImportSource { path, selected: selected.unwrap_or(specifier.selected) },
        binds: selection.binds(modules, &specifier),
        name: Name {
            text: specifier.path,
            member: selection.member.clone(),
            rooted: specifier.rooted,
        },
        test: test_code.hold(node.byte_range().into()),
        passed: (modules.passes_on && declaration == DeclarationId::FILE)
            || one.has(Capture::Passed),
        scope: scope(text, one),
        shared: one.has(Capture::Shared),
        items: if one.has(Capture::StaticImport) { Items::StaticMembers } else { Items::Names },
    };
    read.into_iter().map(import).collect()
}

/// Explicit scope takes precedence over the default for a local import.
fn scope(text: Text, one: &Match) -> Option<String> {
    if let Some(path) = one.get(Capture::ImportScope) {
        return Some(text.flat(path));
    }
    (one.has(Capture::LocalImport) && !one.has(Capture::Passed)).then(String::new)
}

/// One path an import's text names, groups spread, and the name the text gives it, if it gives
/// one.
struct Specifier {
    /// The path, without the joint it starts with where it is rooted.
    path: String,
    selected: Location,
    /// The name the text gives it: `d` of `c as d`.
    alias: Option<String>,
    /// Whether it is from the root: `::a`.
    rooted: bool,
    /// Whether it is everything in the path: `a::*`.
    all: bool,
}

impl Specifier {
    /// Every path in the captured import, for example `a::{b, c as d}` is `a::b` and `a::c`.
    fn read(definition: &Definition, text: Text, node: Node) -> Vec<Self> {
        let modules = &definition.modules;
        let written = text.text(node);
        let after_keyword = |word: &str| {
            let rest = written.strip_prefix(word.trim_end())?;
            (!word.ends_with(' ') || rest.starts_with(char::is_whitespace)).then_some(rest)
        };
        let body = modules.spelling.keyword.as_deref().and_then(after_keyword).unwrap_or(written);
        let embedded = modules.spelling.groups.is_some() || !modules.spelling.alias.is_empty();
        let mut paths = Vec::new();
        let mut add = |path: &str, part: &str, end: usize| {
            let flat = text::flat(path);
            let path = definition.query.unmarked(&flat);
            let selected = if embedded {
                // Use the first token after the final separator, before any alias.
                let last = part.rsplit(modules.separator.as_str()).next().unwrap_or(part);
                let start = end - last.trim_start().len();
                node.descendant_for_byte_range(start, start + 1).unwrap_or(node)
            } else {
                node
            };
            let selected = Location::new(point(selected), selected.end_byte());
            let one = Self::one(path, modules, selected);
            if !one.path.is_empty() {
                paths.push(one);
            }
        };
        match modules.spelling.groups {
            Some(marks) => spread(marks, "", body, node.end_byte() - body.len(), &mut add),
            None => add(body, body, node.end_byte()),
        }
        paths
    }

    /// The one `text` is, without groups.
    fn one(text: &str, modules: &ModuleSystem, selected: Location) -> Self {
        let aliased = modules.spelling.alias.iter().find_map(|word| text.split_once(word.as_str()));
        let (path, alias) = aliased.map_or((text, None), |(path, alias)| (path, Some(alias)));
        let path: String = path.split_whitespace().collect();
        let without = |end: &str| path.strip_suffix(end)?.strip_suffix(modules.separator.as_str());
        let whole = modules.spelling.itself.as_deref().and_then(without);
        let all = modules.spelling.all.iter().find_map(|all| without(all));
        let (path, rooted) = modules.unrooted(all.or(whole).unwrap_or(&path));
        let path = path.to_owned();
        let alias = alias.map(|alias| alias.trim().to_owned());
        Self { all: all.is_some(), path, rooted, alias, selected }
    }
}

/// Adds every path of `text` after `before`, its groups opened: each part beside the others is
/// `before` and itself, or, where it opens a group, what is in the group after its prefix.
/// Keep the original part and its end byte alongside the expanded path.
fn spread(
    marks @ [open, next, close]: [char; 3],
    before: &str,
    text: &str,
    mut start: usize,
    add: &mut impl FnMut(&str, &str, usize),
) {
    for part in text::parts(text, next, &[(open, close)]) {
        let end = start + part.len();
        start = end + next.len_utf8();
        match part.split_once(open) {
            Some((prefix, group)) => {
                // What the group holds ends at the close that is not of a group inside it.
                let inside = text::parts(group, close, &[(open, close)]).next().unwrap_or_default();
                let prefix = format!("{before}{}", prefix.trim());
                spread(marks, &prefix, inside, end - group.len(), add);
            }
            None if part.trim().is_empty() => {}
            None => add(&format!("{before}{}", part.trim()), part, end),
        }
    }
}

/// What an import selects beside the paths its text names, as its match says.
struct Selection {
    /// What it picks out of the module: its `@name`, or the one thing it exports without one.
    member: Option<String>,
    /// The name it gives.
    alias: Option<String>,
    /// Whether it is of everything in there.
    open: bool,
    /// What it leaves out of that.
    but: Vec<String>,
}

impl Selection {
    /// What `one` says, in `text`, as `modules` writes it; `out` are what its text leaves out.
    fn of(modules: &ModuleSystem, text: Text, one: &Match, out: &[Specifier]) -> Self {
        let said = |capture| one.get(capture).map(|name| text.text(name).to_owned());
        let nameless = one.get(Capture::Nameless).and_then(|_| modules.spelling.nameless.clone());
        let last = |path: &str| path.rsplit(modules.separator.as_str()).next().map(str::to_owned);
        let but = out.iter().filter_map(|one| last(&one.path));
        let left = one.captures.iter().filter(|(capture, _)| *capture == Capture::But);
        let but = but.chain(left.map(|(_, name)| text.flat(*name))).collect();
        Self {
            member: said(Capture::Name).or(nameless),
            alias: said(Capture::Alias),
            open: one.has(Capture::Open),
            but,
        }
    }

    /// What `specifier`, of an import that selects this, makes known, and by which name, as
    /// `modules` names an import.
    fn binds(&self, modules: &ModuleSystem, specifier: &Specifier) -> Binding {
        let mut parts = specifier.path.split(modules.separator.as_str()).map(str::to_owned);
        let name =
            self.alias.clone().or_else(|| specifier.alias.clone()).or_else(|| self.member.clone());
        match (name, modules.spelling.default) {
            _ if specifier.all || self.open => Binding::Everything(self.but.clone()),
            (Some(name), _) => Binding::Name(name),
            (None, Naming::Last) => Binding::Name(parts.last().unwrap_or_default()),
            (None, Naming::Declared) => Binding::Declared,
            // With no name it picks nothing out: what it picks out would be its name.
            (None, Naming::First) => {
                let first = parts.next().unwrap_or_default();
                Binding::Root(Name { text: first, member: None, rooted: specifier.rooted })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::spread;

    #[test]
    fn groups_spread() {
        let mut paths = Vec::new();
        spread(
            ['{', ',', '}'],
            "",
            "crate::{api::State, models::{self, wallet::{Id as W, db}}}",
            0,
            &mut |path, _, _| paths.push(path.to_owned()),
        );
        let expected = [
            "crate::api::State",
            "crate::models::self",
            "crate::models::wallet::Id as W",
            "crate::models::wallet::db",
        ];
        assert_eq!(paths, expected);
    }
}
