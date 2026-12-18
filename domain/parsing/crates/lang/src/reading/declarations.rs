//! A file's declarations while it is read.

use std::collections::{HashMap, HashSet};

use tree_sitter::Node;

use super::{Match, Matches, ParamTypes, Region, Text, marked};
use crate::{
    Declaration, DeclarationId, Lines, Point, Span,
    language::Capture,
    unit::{
        declaration::{Kind, Param, Test},
        piece::Shape,
    },
};

/// The declarations of a file, in the order they start, the file first, while what is said of
/// each is read.
pub(crate) struct Declarations {
    all: Vec<Declared>,
    /// The syntax that declares each, by its id: what a mark is written on may be one.
    nodes: HashSet<usize>,
}

impl Declarations {
    /// The declarations `matches` capture in `text`, called `stem`, with all that is said of each.
    /// Each step needs what those before it did: what the query says of a declaration is found
    /// by the node that declares it, so it is said before clauses are joined and the numbers
    /// change; a mark moves a declaration's lead up before the comments above that are added;
    /// what is test code is known from the marks, and the lines of each from the joined clauses;
    /// what a declaration makes is found by where it ends, once that is final.
    pub(crate) fn read(text: Text, matches: &Matches, stem: &str) -> Self {
        let regions = Region::all(matches, |capture| match capture {
            Capture::Kind(kind) => Some(kind),
            _ => None,
        });
        let (mut declarations, map) = Self::declare(text, stem, &regions);
        declarations.describe(text, matches, &map);
        if text.language.definition.query.clauses {
            declarations.join_clauses();
        }
        declarations.lead_with_comments(text, matches);
        declarations.read_owners();
        declarations.count_tests();
        declarations.read_makes(text, matches);
        declarations
    }

    /// The file `text`, called `stem`, and each declaration of `regions`, with its name, its lines
    /// and its type; with the declaration each node declares, by the node's id.
    fn declare(
        text: Text,
        stem: &str,
        regions: &[Region<Kind>],
    ) -> (Self, HashMap<usize, DeclarationId>) {
        let file = Declaration::bare(Kind::File, stem, text.lines());
        let mut all = vec![Declared { declaration: file, span: Span::ALL }];
        let mut map = HashMap::new();
        for (at, one) in regions.iter().enumerate() {
            let lines = Lines::of(one.node, one.last);
            let bare = Declaration::bare(one.meaning, &name(text, regions, at), lines);
            let parent = Some(one.parent.map_or(DeclarationId::FILE, |parent| (parent + 1).into()));
            let mut declaration = Declaration { parent, ..bare };
            declaration.signature.returns =
                one.found.get(Capture::Type).map(|kind| text.flat(kind));
            let span = Span::from(one.node.start_byte()..one.last.end_byte());
            map.insert(one.node.id(), (at as u32 + 1).into());
            all.push(Declared { declaration, span });
        }
        let nodes = map.keys().copied().collect();
        (Self { all, nodes }, map)
    }

    /// Whether `node` declares one of them.
    pub(crate) fn declares(&self, node: Node) -> bool {
        self.nodes.contains(&node.id())
    }

    /// The innermost declaration `node` declares or is in. By position, for a tree is slow to
    /// climb: each step up starts again from its root.
    pub(crate) fn around(&self, node: Node) -> DeclarationId {
        let bytes = node.byte_range();
        // They are in the order they start: the last that starts before it is it, or in
        // something that is.
        let last = self.all.partition_point(|one| one.span.start <= bytes.start).max(1) - 1;
        let parent = |id: &DeclarationId| self.all[id.index()].declaration.parent;
        let mut outer = std::iter::successors(Some(DeclarationId::from(last as u32)), parent);
        outer.find(|id| bytes.end <= self.all[id.index()].span.end).unwrap_or(DeclarationId::FILE)
    }

    /// Says of each declaration what `matches` say of it, in `text`, `map` giving the declaration
    /// each node declares: its attributes, what it is, what it takes and returns, whether it is
    /// public, and test code.
    fn describe(&mut self, text: Text, matches: &Matches, map: &HashMap<usize, DeclarationId>) {
        let types = ParamTypes::of(text, matches);
        // Several patterns may say the same: it is said once.
        let mut once = HashSet::new();
        for (one, capture, node) in matches.said() {
            // `a, b int` are two parameters in one syntax.
            let what = if capture == Capture::Param { one.get(Capture::Name) } else { None };
            let at = self.said_of(one, capture, node, map);
            let Some(at) = at.filter(|at| once.insert((*at, what.unwrap_or(node).id(), capture)))
            else {
                continue;
            };
            let declaration = &mut self.all[at.index()].declaration;
            if capture.marks() {
                declaration.lead = declaration.lead.min(Point::from(node).line);
            }
            say(declaration, capture, text.flat(node), || types.param(text, one, node));
        }
    }

    /// The declaration `node`, captured as `capture` by `one`, says something of: the one the
    /// match says it is `@of`, the one a mark stands before, or the one it is in.
    fn said_of(
        &self,
        one: &Match,
        capture: Capture,
        node: Node,
        map: &HashMap<usize, DeclarationId>,
    ) -> Option<DeclarationId> {
        match one.get(Capture::Of) {
            Some(of) => map.get(&of.id()).copied(),
            None if capture.marks() => {
                let marked = marked(node, |node| map.contains_key(&node.id()));
                marked.and_then(|node| map.get(&node.id()).copied())
            }
            None => Some(self.around(node)),
        }
    }

    /// Makes one declaration of functions written in clauses: those right after one another in one
    /// declaration, of one kind, name and number of parameters. It ends where the last ends, and
    /// has all their attributes and the first one's parameters.
    fn join_clauses(&mut self) {
        // Which declaration each is in the end, by what it was.
        let mut into: Vec<DeclarationId> = Vec::with_capacity(self.all.len());
        // The last right in each.
        let mut last: HashMap<DeclarationId, DeclarationId> = HashMap::new();
        let mut joined: Vec<Declared> = Vec::new();
        for mut one in std::mem::take(&mut self.all) {
            one.declaration.parent = one.declaration.parent.map(|parent| into[parent.index()]);
            let before = one.declaration.parent.and_then(|parent| last.get(&parent)).copied();
            let clause = |before: &DeclarationId| {
                is_clause(&joined[before.index()].declaration, &one.declaration)
            };
            if let Some(before) = before.filter(clause) {
                join(&mut joined[before.index()], one);
                into.push(before);
                continue;
            }
            let id = DeclarationId::from(joined.len() as u32);
            last.extend(one.declaration.parent.map(|parent| (parent, id)));
            joined.push(one);
            into.push(id);
        }
        self.all = joined;
    }

    /// Starts each declaration where the comments right above it start: each on lines of its own,
    /// the last on the line before it or its attributes, the others each on the line before the
    /// next.
    fn lead_with_comments(&mut self, text: Text, matches: &Matches) {
        let comments = matches.captured(Capture::Shape(Shape::Comment));
        let alone = comments.filter(|(_, comment)| text.starts_line(*comment));
        // The first line of each, by its last.
        let above: HashMap<u32, u32> = alone
            .map(|(_, comment)| Lines::of(comment, comment))
            .map(|lines| (lines.last, lines.first))
            .collect();
        for one in &mut self.all[1..] {
            let lead = &mut one.declaration.lead;
            while let Some(first) = lead.checked_sub(1).and_then(|line| above.get(&line)) {
                *lead = *first;
            }
        }
    }

    /// Says of each member which type it is of, where nothing else says: the one it is in.
    fn read_owners(&mut self) {
        for at in 1..self.all.len() {
            let parent =
                self.all[at].declaration.parent.map(|parent| &self.all[parent.index()].declaration);
            let of = parent.filter(|parent| parent.kind.is_type() || parent.kind == Kind::Impl);
            let of = of.map(|of| of.name.clone());
            let owner = &mut self.all[at].declaration.signature.owner;
            *owner = owner.take().or(of);
        }
    }

    /// Says of each declaration the type of the project what it returns names, as `matches` say.
    fn read_makes(&mut self, text: Text, matches: &Matches) {
        for (_, name) in matches.captured(Capture::ReturnsOf) {
            let id = self.around(name);
            self.all[id.index()].declaration.signature.makes = Some(text.flat(name));
        }
    }

    /// Makes all in test code test code, and takes the lines of test code out of all around it.
    fn count_tests(&mut self) {
        for at in 1..self.all.len() {
            let Some(parent) = self.all[at].declaration.parent else { continue };
            if self.all[parent.index()].declaration.is_test() {
                self.all[at].declaration.test = Test::All;
            } else if self.all[at].declaration.is_test() {
                self.leave_out(parent, self.all[at].declaration.size());
            }
        }
    }

    /// Takes `lines` out of the declaration `id` and all around it.
    fn leave_out(&mut self, id: DeclarationId, lines: u32) {
        let mut outer = Some(id);
        while let Some(id) = outer {
            let declaration = &mut self.all[id.index()].declaration;
            if let Test::Part(test) = &mut declaration.test {
                *test += lines;
            }
            outer = declaration.parent;
        }
    }
}

/// A declaration being read, and the bytes it is on: what it holds is in them.
struct Declared {
    declaration: Declaration,
    span: Span,
}

impl From<Declarations> for Vec<Declaration> {
    fn from(declarations: Declarations) -> Self {
        declarations.all.into_iter().map(|one| one.declaration).collect()
    }
}

/// The name of the declaration at `at` of `regions`, as `text` writes it: without what it is
/// written between, and without generic arguments. A field without a name is called by its place:
/// `.0`.
fn name(text: Text, regions: &[Region<Kind>], at: usize) -> String {
    let one = &regions[at];
    let place =
        || regions[..at].iter().filter(|other| other.parent == one.parent).count().to_string();
    let name = match one.found.get(Capture::Name) {
        Some(name) => text.text(name).to_owned(),
        None if one.meaning == Kind::Field => place(),
        None => String::new(),
    };
    text.language.definition.modules.plain(text.unmarked(&name)).to_owned()
}

/// Says of `declaration` what `capture` says: `text`, or the parameter `param` gives.
fn say(
    declaration: &mut Declaration,
    capture: Capture,
    text: String,
    param: impl FnOnce() -> Option<Param>,
) {
    let signature = &mut declaration.signature;
    match capture {
        Capture::Attribute => declaration.attributes.push(text),
        Capture::Returns => signature.returns = Some(text),
        Capture::Implements | Capture::Derives => signature.implements.push(text),
        Capture::Param => signature.params.extend(param()),
        Capture::Owner => signature.owner = Some(text),
        Capture::Public => declaration.public = true,
        Capture::Private => declaration.public = false,
        Capture::Test => declaration.test = Test::All,
        _ => {}
    }
}

/// Whether `later` is a clause of the function `before` is.
fn is_clause(before: &Declaration, later: &Declaration) -> bool {
    let called = matches!(later.kind, Kind::Function | Kind::Method | Kind::Macro);
    let takes = later.signature.params.len() == before.signature.params.len();
    called && takes && before.kind == later.kind && before.name == later.name
}

/// Makes `later` a part of `one`, the clause before it.
fn join(one: &mut Declared, mut later: Declared) {
    one.declaration.lines.last = later.declaration.lines.last;
    one.declaration.attributes.append(&mut later.declaration.attributes);
    one.span.end = later.span.end;
}
