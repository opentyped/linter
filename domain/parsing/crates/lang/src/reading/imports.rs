//! What a file imports.

use tree_sitter::Node;

use super::{Declarations, Match, Matches, Specifier, Text};
use crate::{
    Import, Name, definition::modules::Naming, language::Capture, spans::Spans,
    unit::import::Binding,
};

/// What `text` imports, in the order `matches` capture it, in `declarations`; `test_code` is
/// what is test code.
pub(crate) fn imports(
    text: Text,
    matches: &Matches,
    declarations: &Declarations,
    test_code: &Spans,
) -> Vec<Import> {
    let all = matches.captured(Capture::Import);
    all.flat_map(|(one, node)| import(text, one, node, declarations, test_code)).collect()
}

/// What the import `one` captures as `node` names, groups spread: `a.{b => _, _}` is all of `a`
/// but `b`.
fn import(
    text: Text,
    one: &Match,
    node: Node,
    declarations: &Declarations,
    test_code: &Spans,
) -> Vec<Import> {
    let modules = &text.language.definition.modules;
    let written = text.unmarked(&text.line(node)).to_owned();
    let (out, read): (Vec<_>, Vec<_>) =
        Specifier::read(&written, modules).into_iter().partition(|one| {
            one.alias.as_ref().is_some_and(|name| modules.spelling.all.contains(name))
        });
    let selection = Selection::of(text, one, &out);
    let import = |specifier: Specifier| Import {
        declaration: declarations.around(node),
        point: node.into(),
        binds: selection.binds(text, &specifier),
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
    /// What `one` says, in `text`; `out` are what its text leaves out.
    fn of(text: Text, one: &Match, out: &[Specifier]) -> Self {
        let modules = &text.language.definition.modules;
        let said = |capture| one.get(capture).map(|name| text.text(name).to_owned());
        let nameless = one.get(Capture::Nameless).and_then(|_| modules.spelling.nameless.clone());
        let last = |path: &str| path.rsplit(modules.separator.as_str()).next().map(str::to_owned);
        let but = out.iter().filter_map(|one| last(&one.path));
        let left = one.captures.iter().filter(|(capture, _)| *capture == Capture::But);
        let but = but.chain(left.map(|(_, name)| text.line(*name))).collect();
        Self {
            member: said(Capture::Name).or(nameless),
            alias: said(Capture::Alias),
            open: one.has(Capture::Open),
            but,
        }
    }

    /// What `specifier`, of an import that selects this, makes known, and by which name.
    fn binds(&self, text: Text, specifier: &Specifier) -> Binding {
        let modules = &text.language.definition.modules;
        let mut parts = specifier.path.split(modules.separator.as_str()).map(str::to_owned);
        let name =
            self.alias.clone().or_else(|| specifier.alias.clone()).or_else(|| self.member.clone());
        match (name, modules.spelling.default) {
            _ if specifier.all || self.open => Binding::Everything(self.but.clone()),
            (Some(name), _) => Binding::Name(name),
            (None, Naming::Last) => Binding::Name(parts.last().unwrap_or_default()),
            (None, Naming::Declared) => Binding::Declared,
            (None, Naming::First) => {
                let first = parts.next().unwrap_or_default();
                Binding::Root(Name {
                    text: first,
                    member: self.member.clone(),
                    rooted: specifier.rooted,
                })
            }
        }
    }
}
