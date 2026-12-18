//! A file's declarations while it is read.

use std::collections::{HashMap, HashSet};

use tree_sitter::Node;

use super::{Declared, Nested, ParamTypes, Source, row, tested::next};
use crate::{
    Declaration, Kind, Lines, Param, Shape, Span, Test,
    language::{Capture, Match, Matches},
};

/// The declarations of a file, in the order they start, the file first, while what is said of
/// each is read.
pub(crate) struct Declarations(Vec<Declared>);

/// The declaration each node declares, by the node's id.
pub(crate) type DeclaredMap = HashMap<usize, u32>;

impl Declarations {
    /// The file `source`, called `stem`, and each declaration of `nested`, with its name, its lines
    /// and its type; with the declaration each node declares.
    pub(crate) fn declare(
        source: Source,
        stem: &str,
        nested: &[Nested<Kind>],
    ) -> (Self, DeclaredMap) {
        let file = Declaration::bare(Kind::File, stem, source.lines());
        let mut all = vec![Declared { declaration: file, span: Span::ALL }];
        let mut map = DeclaredMap::new();
        for (at, one) in nested.iter().enumerate() {
            let lines = Lines::of(one.node, one.last);
            let bare = Declaration::bare(one.meaning, &name(source, nested, at), lines);
            let parent = Some(one.parent.map_or(0, |parent| parent + 1));
            let mut declaration = Declaration { parent, ..bare };
            declaration.signature.returns = one.kind.map(|kind| source.line(kind));
            let span = Span::from(one.node.start_byte()..one.last.end_byte());
            map.insert(one.node.id(), at as u32 + 1);
            all.push(Declared { declaration, span });
        }
        (Self(all), map)
    }

    /// The declaration numbered `at`.
    fn get(&mut self, at: u32) -> &mut Declaration {
        &mut self.0[at as usize].declaration
    }

    /// The innermost declaration `node` declares or is in. By position, for a tree is slow to
    /// climb: each step up starts again from its root.
    pub(crate) fn around(&self, node: Node) -> u32 {
        let bytes = node.byte_range();
        // They are in the order they start: the last that starts before it is it, or in
        // something that is.
        let last = self.0.partition_point(|one| one.span.start <= bytes.start).max(1) - 1;
        let parent = |at: &u32| self.0[*at as usize].declaration.parent;
        let mut outer = std::iter::successors(Some(last as u32), parent);
        outer.find(|at| bytes.end <= self.0[*at as usize].span.end).unwrap_or(0)
    }

    /// Says of each declaration what `matches` say of it, in `source`, `map` giving the declaration
    /// each node declares: its attributes, what it is, what it takes and returns, whether it is
    /// public, and test code.
    pub(crate) fn describe(&mut self, source: Source, matches: &Matches, map: &DeclaredMap) {
        let not: HashSet<usize> =
            matches.captured(Capture::Not).map(|(_, node)| node.id()).collect();
        let mut said: Vec<_> = matches
            .captures()
            .filter(|(_, capture, node)| capture.says() && !not.contains(&node.id()))
            .collect();
        said.sort_by_key(|(.., node)| node.start_byte());
        let types = ParamTypes::of(source, matches);
        let (mut once, mut inside) = (HashSet::new(), 0);
        for (one, capture, node) in said {
            // What a parameter that is a function takes, the function around it does not.
            if capture == Capture::Param && node.end_byte() < inside {
                continue;
            }
            if capture == Capture::Param {
                inside = inside.max(node.end_byte());
            }
            // `a, b int` are two parameters in one syntax.
            let what = if capture == Capture::Param { one.get(Capture::Name) } else { None };
            let at = self.said_of(one, capture, node, map);
            let Some(at) = at.filter(|at| once.insert((*at, what.unwrap_or(node).id(), capture)))
            else {
                continue;
            };
            if matches!(capture, Capture::Attribute | Capture::Derives | Capture::Test) {
                let declaration = self.get(at);
                declaration.lead = declaration.lead.min(row(node));
            }
            let text = source.line(node);
            let param = || types.param(source, one, node);
            say(self.get(at), capture, text, param);
        }
    }

    /// The declaration `node`, captured as `capture` by `one`, says something of: the one the
    /// match says it is `@of`, the one a mark stands before, or the one it is in.
    fn said_of(&self, one: &Match, capture: Capture, node: Node, map: &DeclaredMap) -> Option<u32> {
        match (one.get(Capture::Of), capture) {
            (Some(of), _) => map.get(&of.id()).copied(),
            (None, Capture::Attribute | Capture::Derives | Capture::Test) => after(node, map),
            _ => Some(self.around(node)),
        }
    }

    /// Makes one declaration of functions written in clauses: those right after one another in one
    /// declaration, of one kind, name and number of parameters. It ends where the last ends, and
    /// has all their attributes and the first one's parameters.
    pub(crate) fn join_clauses(&mut self) {
        // Which declaration each is in the end, by what it was.
        let mut into: Vec<u32> = Vec::with_capacity(self.0.len());
        let mut last: HashMap<u32, u32> = HashMap::new();
        let mut joined: Vec<Declared> = Vec::new();
        for mut one in std::mem::take(&mut self.0) {
            one.declaration.parent = one.declaration.parent.map(|parent| into[parent as usize]);
            let before = one.declaration.parent.and_then(|parent| last.get(&parent)).copied();
            let clause =
                |before: &u32| is_clause(&joined[*before as usize].declaration, &one.declaration);
            let before = before.filter(clause);
            if let Some(before) = before {
                join(&mut joined[before as usize], one);
                into.push(before);
                continue;
            }
            let at = joined.len() as u32;
            last.extend(one.declaration.parent.map(|parent| (parent, at)));
            joined.push(one);
            into.push(at);
        }
        self.0 = joined;
    }

    /// Starts each declaration where the comments right above it start: each on lines of its own,
    /// the last on the line before it or its attributes, the others each on the line before the
    /// next.
    pub(crate) fn lead(&mut self, source: Source, matches: &Matches) {
        let comments = matches.captured(Capture::Shape(Shape::Comment));
        let alone = comments.filter(|(_, comment)| source.starts_line(*comment));
        // The first line of each, by its last.
        let above: HashMap<u32, u32> = alone
            .map(|(_, comment)| Lines::of(comment, comment))
            .map(|lines| (lines.last, lines.first))
            .collect();
        for one in &mut self.0[1..] {
            let lead = &mut one.declaration.lead;
            while let Some(first) = lead.checked_sub(1).and_then(|line| above.get(&line)) {
                *lead = *first;
            }
        }
    }

    /// Says of each member which type it is of, where nothing else says: the one it is in.
    pub(crate) fn own(&mut self) {
        for at in 1..self.0.len() {
            let parent =
                self.0[at].declaration.parent.map(|parent| &self.0[parent as usize].declaration);
            let of = parent.filter(|parent| parent.kind.is_type() || parent.kind == Kind::Impl);
            let of = of.map(|of| of.name.clone());
            let owner = &mut self.0[at].declaration.signature.owner;
            *owner = owner.take().or(of);
        }
    }

    /// Says of each declaration the type of the project what it returns names, as `matches` say.
    pub(crate) fn make(&mut self, source: Source, matches: &Matches) {
        for (_, name) in matches.captured(Capture::ReturnsOf) {
            let at = self.around(name);
            self.get(at).signature.makes = Some(source.line(name));
        }
    }

    /// Makes all in test code test code, and takes the lines of test code out of all around it.
    pub(crate) fn count_tests(&mut self) {
        for at in 1..self.0.len() {
            let Some(parent) = self.0[at].declaration.parent else { continue };
            if self.0[parent as usize].declaration.is_test() {
                self.0[at].declaration.test = Test::All;
            } else if self.0[at].declaration.is_test() {
                self.leave_out(parent, self.0[at].declaration.size());
            }
        }
    }

    /// Takes `lines` out of the declaration `at` and all around it.
    fn leave_out(&mut self, at: u32, lines: u32) {
        let mut outer = Some(at);
        while let Some(at) = outer {
            let declaration = self.get(at);
            if let Test::Lines(test) = &mut declaration.test {
                *test += lines;
            }
            outer = declaration.parent;
        }
    }
}

impl From<Declarations> for Vec<Declaration> {
    fn from(declarations: Declarations) -> Self {
        declarations.0.into_iter().map(|one| one.declaration).collect()
    }
}

/// The name of the declaration at `at` of `nested`, as `source` writes it: without what it is
/// written between, and without generic arguments. A field without a name is called by its place:
/// `.0`.
fn name(source: Source, nested: &[Nested<Kind>], at: usize) -> String {
    let one = &nested[at];
    let place =
        || nested[..at].iter().filter(|other| other.parent == one.parent).count().to_string();
    let name = match one.name {
        Some(name) => source.text(name).to_owned(),
        None if one.meaning == Kind::Field => place(),
        None => String::new(),
    };
    source.language.definition.imports.plain(source.unmarked(&name)).to_owned()
}

/// The declaration an attribute at `node` is written on: the one it stands before, or is the
/// first part of.
fn after(mut node: Node, map: &DeclaredMap) -> Option<u32> {
    let declares = |node: Node| map.get(&node.id()).copied();
    loop {
        let next = next(node);
        let parent = node.parent()?;
        if let Some(at) = next.and_then(declares).or_else(|| declares(parent)) {
            return Some(at);
        }
        if next.is_some() {
            return None;
        }
        node = parent;
    }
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
