//! What a file imports.

use tree_sitter::Node;

use super::{Declarations, Source, Tested};
use crate::{
    Given, Import, Name, Naming,
    language::{Capture, Match, Matches},
    specifier::Specifier,
};

/// What `source` imports, in the order `matches` capture it, in `declarations`; `tested` marks
/// test code.
pub(crate) fn imports(
    source: Source,
    matches: &Matches,
    declarations: &Declarations,
    tested: &Tested,
) -> Vec<Import> {
    let all = matches.captured(Capture::Import);
    all.flat_map(|(one, node)| import(source, one, node, declarations, tested)).collect()
}

/// What the import `one` captures as `node` names, groups spread: `a.{b => _, _}` is all of `a`
/// but `b`.
fn import(
    source: Source,
    one: &Match,
    node: Node,
    declarations: &Declarations,
    tested: &Tested,
) -> Vec<Import> {
    let modules = &source.language.definition.imports;
    let text = source.unmarked(&source.line(node)).to_owned();
    let (out, read): (Vec<_>, Vec<_>) =
        Specifier::read(&text, modules).into_iter().partition(|one| {
            one.alias.as_ref().is_some_and(|name| modules.spelling.all.contains(name))
        });
    let selection = Selection::of(source, one, &out);
    let import = |specifier: Specifier| Import {
        declaration: declarations.around(node),
        point: node.into(),
        gives: selection.gives(source, &specifier),
        name: Name {
            text: specifier.path,
            member: selection.member.clone(),
            rooted: specifier.rooted,
        },
        test: tested.holds(node),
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
    /// What `one` says, in `source`; `out` are what its text leaves out.
    fn of(source: Source, one: &Match, out: &[Specifier]) -> Self {
        let modules = &source.language.definition.imports;
        let said = |capture| one.get(capture).map(|name| source.text(name).to_owned());
        let nameless = one.get(Capture::Nameless).and_then(|_| modules.spelling.nameless.clone());
        let last = |path: &str| path.rsplit(modules.separator.as_str()).next().map(str::to_owned);
        let but = out.iter().filter_map(|one| last(&one.path));
        let left = one.captures.iter().filter(|(capture, _)| *capture == Capture::But);
        let but = but.chain(left.map(|(_, name)| source.line(*name))).collect();
        Self {
            member: said(Capture::Name).or(nameless),
            alias: said(Capture::Alias),
            open: one.has(Capture::Open),
            but,
        }
    }

    /// What `specifier`, of an import that selects this, makes known, and by which name.
    fn gives(&self, source: Source, specifier: &Specifier) -> Given {
        let modules = &source.language.definition.imports;
        let mut parts = specifier.path.split(modules.separator.as_str()).map(str::to_owned);
        let name =
            self.alias.clone().or_else(|| specifier.alias.clone()).or_else(|| self.member.clone());
        match (name, modules.spelling.default) {
            _ if specifier.all || self.open => Given::Everything(self.but.clone()),
            (Some(name), _) => Given::Name(name),
            (None, Naming::Last) => Given::Name(parts.last().unwrap_or_default()),
            (None, Naming::Declared) => Given::Declared,
            (None, Naming::First) => {
                let text = parts.next().unwrap_or_default();
                Given::Root(Name { text, member: self.member.clone(), rooted: specifier.rooted })
            }
        }
    }
}
