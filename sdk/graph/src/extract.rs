//! One file's nodes and names, as its language's query captures them.

use std::collections::{HashMap, HashSet};

use tree_sitter::{Node as Piece, Tree};

use crate::{
    Allow, Kind, Node, Param, Shape, Signature, Span, Syntax,
    language::{Dialect, Language, Role},
    name::Names,
    outline::{Match, matches, outline, span},
    reader::Reader,
};

/// What one file says, before anything is known of the others.
#[derive(Default)]
pub(crate) struct Facts {
    /// In source order, the file first; ids start at 0.
    pub(crate) nodes: Vec<Node>,
    pub(crate) code: Vec<Syntax>,
    pub(crate) names: Names,
    pub(crate) allows: Vec<Allow>,
    /// Whether part of it did not parse.
    pub(crate) broken: bool,
}

/// Reads `tree`, the syntax of `source`; `name` is the file's, without its extension.
pub(crate) fn extract(
    (language, dialect): (&Language, &Dialect),
    tree: &Tree,
    source: &str,
    name: &str,
) -> Facts {
    let matches = matches(dialect, tree, source);
    let last = source.lines().count().max(1) as u32;
    let file = Node::new(Kind::File, name, Span { first: 1, last, test: 0 });
    let mut reader = Reader {
        language,
        source,
        index: HashMap::new(),
        nodes: vec![file],
        // The file is all of it.
        bytes: std::iter::once(0..usize::MAX).collect(),
    };
    reader.declare(&matches);
    reader.describe(&matches);
    reader.own();
    reader.count();
    let (names, code) = (reader.names(&matches), reader.code(&matches));
    let allows = reader.allows(&matches);
    Facts { nodes: reader.nodes, code, names, allows, broken: tree.root_node().has_error() }
}

impl Reader<'_> {
    /// Makes a node of everything declared.
    fn declare(&mut self, matches: &[Match]) {
        let declared = outline(matches, |role| match role {
            Role::Declares(kind) => Some(kind),
            _ => None,
        });
        for (at, one) in declared.iter().enumerate() {
            // `Wallet<T>` and `Wallet` are one name.
            let name = one.name.map_or("", |name| self.text(name));
            let name = name.split(['<', '(', '[', ' ']).next().unwrap_or_default();
            // The file is the first node, so what is declared is one further.
            self.nodes.push(Node {
                id: at as u32 + 1,
                parent: Some(one.parent.map_or(0, |parent| parent + 1)),
                public: self.language.manifest.public.is_some_and(|public| public.is(name)),
                signature: Signature {
                    kind: one.kind.map(|kind| self.line(kind)),
                    ..Signature::default()
                },
                ..Node::new(one.is, name, span(one.syntax))
            });
            self.index.insert(one.syntax.id(), at as u32 + 1);
            self.bytes.push(one.syntax.byte_range());
        }
    }

    /// The code inside what is declared.
    fn code(&self, matches: &[Match]) -> Vec<Syntax> {
        let shaped = outline(matches, |role| match role {
            Role::Shapes(shape) => Some(shape),
            _ => None,
        });
        let arm = |at: u32| shaped[at as usize].is == Shape::Arm;
        let code = shaped.iter().map(|one| Syntax {
            shape: one.is,
            // In some languages an `else if` is inside the `else` before it, in others
            // beside it. Here, every arm is right under its branch.
            parent: std::iter::successors(one.parent, |at| shaped[*at as usize].parent)
                .find(|at| one.is != Shape::Arm || !arm(*at)),
            node: self.around(one.syntax),
            span: span(one.syntax),
            text: match one.is {
                Shape::Call => one.name.map_or_else(
                    || self.called(one.syntax, one.arguments),
                    |name| self.called(name, None),
                ),
                Shape::Literal | Shape::Comment => self.text(one.syntax).to_owned(),
                _ => String::new(),
            },
        });
        code.collect()
    }

    /// Adds what is said of each node elsewhere in its syntax.
    fn describe(&mut self, matches: &[Match]) {
        let not: HashSet<usize> =
            matches.iter().filter_map(|one| Some(one.get(Role::Not)?.id())).collect();
        let captures = matches.iter().flat_map(|one| one.captures.iter().map(move |of| (one, *of)));
        let says = |role: Role, syntax: Piece| role.says() && !not.contains(&syntax.id());
        let mut captures: Vec<_> =
            captures.filter(|(_, (role, syntax))| says(*role, *syntax)).collect();
        captures.sort_by_key(|(_, (_, syntax))| syntax.start_byte());
        // Several patterns may capture the same syntax: it is said once.
        let mut said = HashSet::new();
        let mut inside = 0;
        for (one, (role, syntax)) in captures {
            if role == Role::Param {
                // What a parameter that is a function takes, the function around it does not.
                let within = syntax.end_byte() < inside;
                inside = inside.max(syntax.end_byte());
                if within {
                    continue;
                }
            }
            // `a, b int` are two parameters in one syntax.
            let what = if role == Role::Param { one.get(Role::Name) } else { None };
            let node = self.said_of(one, role, syntax);
            let key = (what.unwrap_or(syntax).id(), role);
            if let Some(node) = node.filter(|node| said.insert((*node, key))) {
                self.say(node, one, role, syntax);
            }
        }
    }

    /// The node `syntax` says something of.
    fn said_of(&self, one: &Match, role: Role, syntax: Piece) -> Option<u32> {
        match (one.get(Role::Of), role) {
            (Some(of), _) => self.index.get(&of.id()).copied(),
            (None, Role::Attribute | Role::Test) => self.after(syntax),
            _ => Some(self.around(syntax)),
        }
    }

    fn say(&mut self, node: u32, one: &Match, role: Role, syntax: Piece) {
        let (text, param) = (self.line(syntax), self.param(one));
        let node = &mut self.nodes[node as usize];
        match role {
            Role::Attribute => node.signature.attributes.push(text),
            Role::Returns => node.signature.kind = Some(text),
            Role::Param => node.signature.params.extend(param),
            Role::Owner => node.signature.of = Some(text),
            Role::Public => node.public = true,
            Role::Private => node.public = false,
            Role::Test => node.test = true,
            _ => {}
        }
    }

    /// Says of each member which type it is of: the one it is in.
    fn own(&mut self) {
        for at in 1..self.nodes.len() {
            let parent = self.nodes[at].parent.map(|parent| &self.nodes[parent as usize]);
            let of = parent.filter(|parent| parent.kind.is_type() || parent.kind == Kind::Impl);
            let of = of.map(|of| of.name.clone());
            let own = &mut self.nodes[at].signature.of;
            *own = own.take().or(of);
        }
    }

    fn param(&self, one: &Match) -> Option<Param> {
        let name = self.line(one.get(Role::Name)?);
        Some(Param { name, kind: one.get(Role::Type).map(|kind| self.line(kind)) })
    }

    /// Takes test code out of what it is in: its lines, and whatever is inside it is test.
    fn count(&mut self) {
        for at in 1..self.nodes.len() {
            let Some(parent) = self.nodes[at].parent else { continue };
            if self.nodes[parent as usize].test {
                self.nodes[at].test = true;
            } else if self.nodes[at].test {
                self.leave_out(parent, self.nodes[at].span.lines());
            }
        }
    }

    /// Takes `lines` out of `node` and all around it.
    fn leave_out(&mut self, node: u32, lines: u32) {
        let mut outer = Some(node);
        while let Some(node) = outer.map(|outer| &mut self.nodes[outer as usize]) {
            node.span.test += lines;
            outer = node.parent;
        }
    }
}
