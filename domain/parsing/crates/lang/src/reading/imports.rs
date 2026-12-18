//! What a file imports.

use tree_sitter::Node;

use super::{Declarations, Match, Matches, Specifier};
use crate::{
    Definition, Import, Name,
    definition::{Capture, ModuleSystem, modules::Naming},
    text::{Spans, Text},
    unit::import::Binding,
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
    let written = definition.query.unmarked(&text.flat(node)).to_owned();
    let (out, read): (Vec<_>, Vec<_>) =
        Specifier::read(&written, modules).into_iter().partition(|one| {
            one.alias.as_ref().is_some_and(|name| modules.spelling.all.contains(name))
        });
    let selection = Selection::of(modules, text, one, &out);
    let import = |specifier: Specifier| Import {
        declaration: declarations.around(node),
        point: node.into(),
        binds: selection.binds(modules, &specifier),
        name: Name {
            text: specifier.path,
            member: selection.member.clone(),
            rooted: specifier.rooted,
        },
        test: test_code.hold(node.byte_range().into()),
        passed: modules.passes_on || one.has(Capture::Passed),
        shared: one.has(Capture::Shared),
    };
    read.into_iter().map(import).collect()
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
