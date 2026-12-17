//! One file's nodes and names, as its language's query captures them.

use std::{
    collections::{HashMap, HashSet},
    ops::Range,
};

use tree_sitter::{Node as Piece, Tree};

use crate::{
    Allow, Kind, Node, Param, Shape, Signature, Span, Syntax,
    allow::allows,
    clause::join,
    language::{Dialect, Language, Role},
    name::{Namer, Names},
    outline::{Match, matches, outline},
    reader::{Reader, Source},
    typed::{Placed, Types},
};

/// What one file says, before anything is known of the others.
#[derive(Default)]
pub struct Extract {
    /// In source order, the file first; ids start at 0.
    pub nodes: Vec<Node>,
    /// The code in them, in source order.
    pub code: Vec<Syntax>,
    /// What it names, and the names it gives.
    pub names: Names,
    /// The types its declarations are said to be of.
    pub types: Types,
    /// What its comments let off.
    pub allows: Vec<Allow>,
    /// The line of the first part of it that did not parse.
    pub broken: Option<u32>,
}

impl Extract {
    /// Reads `tree`, the syntax of `source`; `name` is the file's, without its extension.
    pub(crate) fn read(
        (language, dialect): (&Language, &Dialect),
        tree: &Tree,
        source: &str,
        name: &str,
    ) -> Self {
        let matches = matches(dialect, tree, source);
        let last = source.lines().count().max(1) as u32;
        let file = Node::new(Kind::File, name, Span { first: 1, last, test: 0 });
        let mut reader = Reader {
            source: Source { language, all: source },
            index: HashMap::new(),
            nodes: vec![file],
            // The file is all of it.
            bytes: std::iter::once(0..usize::MAX).collect(),
            tested: Vec::new(),
        };
        let mut declaring = Declaring { reader: &mut reader };
        declaring.declare(&matches);
        let placed = declaring.describe(&matches);
        let placed =
            if language.definition.query.clauses { join(&mut reader, placed) } else { placed };
        let mut declaring = Declaring { reader: &mut reader };
        declaring.own();
        declaring.count();
        let names = Namer { reader: &reader }.names(&matches);
        let types = Types::read(&reader, &matches, &placed);
        let (code, allows) = (code(&reader, &matches), allows(&reader, &matches));
        let broken = broken(tree.root_node()).or_else(|| misread(&matches));
        Self { nodes: reader.nodes, code, names, types, allows, broken }
    }
}

/// The line of the first thing in `node` that did not parse.
fn broken(node: tree_sitter::Node) -> Option<u32> {
    if !node.has_error() {
        return None;
    }
    let mut cursor = node.walk();
    let inside = node.children(&mut cursor).find_map(broken);
    inside.or_else(|| Some(node.start_position().row as u32 + 1))
}

/// The line of the first thing of `matches` that the grammar takes for what it is not.
fn misread(matches: &[Match]) -> Option<u32> {
    let of = |role: Role| {
        let all = matches.iter().flat_map(|one| &one.captures);
        all.filter(move |(is, _)| *is == role).map(|(_, syntax)| syntax)
    };
    let known: HashSet<usize> = of(Role::Nothing).map(Piece::id).collect();
    let lines = of(Role::Broken).filter(|syntax| !known.contains(&syntax.id()));
    lines.map(|syntax| syntax.start_position().row as u32 + 1).min()
}

/// Finds what a file declares, and what is said of each.
struct Declaring<'r, 'a> {
    reader: &'r mut Reader<'a>,
}

impl Declaring<'_, '_> {
    /// Makes a node of everything declared.
    fn declare(&mut self, matches: &[Match]) {
        let declared = outline(matches, |role, _| match role {
            Role::Declares(kind) => Some(kind),
            _ => None,
        });
        for (at, one) in declared.iter().enumerate() {
            // `Wallet<T>` and `Wallet` are one name.
            let before = || declared[..at].iter().filter(|other| other.parent == one.parent);
            // A field without a name is called by its place: `.0`.
            let placed = one.is == Kind::Field && one.name.is_none();
            let place = if placed { before().count().to_string() } else { String::new() };
            let name = one.name.map_or(place.as_str(), |it| self.reader.source.text(it));
            let name = self.reader.source.unmarked(name);
            let name = self.reader.source.language.definition.imports.plain(name);
            // The file is the first node, so what is declared is one further.
            self.reader.nodes.push(Node {
                id: at as u32 + 1,
                parent: Some(one.parent.map_or(0, |parent| parent + 1)),
                signature: Signature {
                    kind: one.kind.map(|kind| self.reader.source.line(kind)),
                    ..Signature::default()
                },
                ..Node::new(one.is, name, Span::of(one.syntax, one.last))
            });
            self.reader.index.insert(one.syntax.id(), at as u32 + 1);
            self.reader.bytes.push(one.syntax.start_byte()..one.last.end_byte());
        }
    }

    /// Adds what is said of each node elsewhere in its syntax; every parameter there is.
    fn describe<'m, 't>(&mut self, matches: &'m [Match<'t>]) -> Vec<Placed<'m, 't>> {
        let not: HashSet<usize> =
            matches.iter().filter_map(|one| Some(one.get(Role::Not)?.id())).collect();
        let captures = matches.iter().flat_map(|one| one.captures.iter().map(move |of| (one, *of)));
        let says = |role: Role, syntax: Piece| role.says() && !not.contains(&syntax.id());
        let mut captures: Vec<_> =
            captures.filter(|(_, (role, syntax))| says(*role, *syntax)).collect();
        captures.sort_by_key(|(_, (_, syntax))| syntax.start_byte());
        // Several patterns may capture the same syntax: it is said once.
        let (mut said, mut placed) = (HashSet::new(), Vec::new());
        let mut inside = 0;
        for (one, (role, syntax)) in captures {
            if role == Role::Test {
                let marked = one.get(Role::Of).or_else(|| Reader::next(syntax));
                self.reader.tested.extend(marked.map(|marked| marked.byte_range()));
            }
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
            let Some(node) = node.filter(|node| said.insert((*node, key))) else { continue };
            self.say(node, one, role, syntax);
            let params = &self.reader.nodes[node as usize].signature.params;
            let at = what.map(|_| params.len() - 1);
            placed.extend(at.map(|at| (node, at, one, syntax)));
        }
        placed
    }

    /// The node `syntax` says something of.
    fn said_of(&self, one: &Match, role: Role, syntax: Piece) -> Option<u32> {
        match (one.get(Role::Of), role) {
            (Some(of), _) => self.reader.index.get(&of.id()).copied(),
            (None, Role::Attribute | Role::Derives | Role::Test) => self.reader.after(syntax),
            _ => Some(self.reader.around(syntax)),
        }
    }

    fn say(&mut self, node: u32, one: &Match, role: Role, syntax: Piece) {
        let (text, param) = (self.reader.source.line(syntax), self.param(one));
        let node = &mut self.reader.nodes[node as usize];
        match role {
            Role::Attribute => node.signature.attributes.push(text),
            Role::Returns => node.signature.kind = Some(text),
            Role::Implements | Role::Derives => node.signature.implements.push(text),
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
        for at in 1..self.reader.nodes.len() {
            let parent =
                self.reader.nodes[at].parent.map(|parent| &self.reader.nodes[parent as usize]);
            let of = parent.filter(|parent| parent.kind.is_type() || parent.kind == Kind::Impl);
            let of = of.map(|of| of.name.clone());
            let own = &mut self.reader.nodes[at].signature.of;
            *own = own.take().or(of);
        }
    }

    fn param(&self, one: &Match) -> Option<Param> {
        let name = self.reader.source.line(one.get(Role::Name)?);
        Some(Param {
            name,
            kind: one.get(Role::Type).map(|kind| self.reader.source.line(kind)),
            of: None,
            outside: false,
        })
    }

    /// Takes test code out of what it is in: its lines, and whatever is inside it is test.
    fn count(&mut self) {
        for at in 1..self.reader.nodes.len() {
            let Some(parent) = self.reader.nodes[at].parent else { continue };
            if self.reader.nodes[parent as usize].test {
                self.reader.nodes[at].test = true;
            } else if self.reader.nodes[at].test {
                self.leave_out(parent, self.reader.nodes[at].span.lines());
            }
        }
    }

    /// Takes `lines` out of `node` and all around it.
    fn leave_out(&mut self, node: u32, lines: u32) {
        let mut outer = Some(node);
        while let Some(node) = outer.map(|outer| &mut self.reader.nodes[outer as usize]) {
            node.span.test += lines;
            outer = node.parent;
        }
    }
}

/// The code inside what is declared.
fn code(reader: &Reader, matches: &[Match]) -> Vec<Syntax> {
    let mut said: Vec<Range<usize>> =
        matches.iter().filter_map(|one| Some(one.get(Role::Attribute)?.byte_range())).collect();
    said.sort_by_key(|bytes| bytes.start);
    // What an attribute says is said of a node, and not by its code.
    let in_attribute = |syntax: Piece| {
        let before = said.partition_point(|bytes| bytes.start <= syntax.start_byte());
        before.checked_sub(1).is_some_and(|at| syntax.end_byte() <= said[at].end)
    };
    let shaped = outline(matches, |role, _| match role {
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
        node: reader.around(one.syntax),
        span: Span::of(one.syntax, one.last),
        attribute: in_attribute(one.syntax),
        text: match one.is {
            Shape::Call => one.name.map_or_else(
                || reader.source.call(one.syntax, one.arguments),
                |name| reader.source.call(name, None),
            ),
            // Text between tags has what indents it around it.
            Shape::Literal | Shape::Comment => reader.source.text(one.syntax).trim().to_owned(),
            _ => String::new(),
        },
    });
    code.collect()
}
