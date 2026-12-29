//! A file's declarations while it is read.

use position::{Line, Span};
use std::collections::{HashMap, HashSet};

use tree_sitter::Node;

use super::{Match, Matches, ParamTypes, Region, written_on};
use crate::{
    Declaration, DeclarationId, Definition,
    definition::Capture,
    text::{Text, lines, point},
    unit::{
        declaration::{Kind, Test, Visibility},
        piece::Shape,
    },
};

/// The declarations of a file, in the order they start, the file first, while what is said of
/// each is read.
pub(crate) struct Declarations {
    /// Each, in the order they start, the file first.
    all: Vec<Declaration>,
    /// The declaration each node declares, by the node's id: what an annotation is written on may be one.
    by_node: HashMap<usize, DeclarationId>,
}

impl Declarations {
    /// The declarations `matches` capture in `text`, called `stem`, with all that is said of each,
    /// as `definition` says they are written.
    /// Each step needs what those before it did: what the query says of a declaration is found
    /// by the node that declares it, so it is said before clauses are joined and the numbers
    /// change; an annotation moves a declaration's lead up before the comments above that are added;
    /// what is test code is known from the test annotations, and the lines of each from the joined clauses;
    /// what a declaration makes is found by where it ends, once that is final.
    pub(crate) fn read(definition: &Definition, text: Text, matches: &Matches, stem: &str) -> Self {
        let regions = Region::all(matches, |capture| match capture {
            Capture::Kind(kind) => Some(kind),
            _ => None,
        });
        let mut declarations = Self::declare(definition, text, stem, &regions);
        declarations.describe(text, matches);
        declarations.publish(text, matches);
        if definition.query.clauses {
            declarations.join_clauses();
        }
        declarations.lead_with_comments(text, matches);
        declarations.read_owners();
        declarations.count_tests();
        declarations.read_makes(text, matches);
        declarations
    }

    /// The file `text`, called `stem`, and each declaration of `regions`, with its name, its lines
    /// and its type, as `definition` writes them.
    fn declare(definition: &Definition, text: Text, stem: &str, regions: &[Region<Kind>]) -> Self {
        let mut file = Declaration::bare(Kind::File, stem, text.lines());
        file.source.span = (0..text.text.len()).into();
        let mut all = vec![file];
        let mut by_node = HashMap::new();
        // The file is first: each region declares the one after its place.
        let id = |at: u32| DeclarationId::from(at + 1);
        for (at, one) in regions.iter().enumerate() {
            let lines = lines(one.node, one.last);
            let bare = Declaration::bare(one.meaning, &name(definition, text, regions, at), lines);
            let parent = Some(one.parent.map_or(DeclarationId::FILE, id));
            let mut declaration = Declaration { parent, ..bare };
            declaration.signature.returns =
                one.found.get(Capture::Type).map(|kind| text.flat(kind));
            declaration.source.span = Span::from(one.node.start_byte()..one.last.end_byte());
            declaration.source.name =
                one.found.get(Capture::Name).map(|name| name.byte_range().into());
            by_node.insert(one.node.id(), id(at as u32));
            all.push(declaration);
        }
        Self { all, by_node }
    }

    /// Whether `node` declares one of them.
    pub(crate) fn declares(&self, node: Node) -> bool {
        self.by_node.contains_key(&node.id())
    }

    /// The innermost declaration `node` declares or is in. By position, for a tree is slow to
    /// climb: each step up starts again from its root.
    pub(crate) fn around(&self, node: Node) -> DeclarationId {
        let bytes = node.byte_range();
        // They are in the order they start: the last that starts before it is it, or in
        // something that is.
        let last = self.all.partition_point(|one| one.source.span.start <= bytes.start).max(1) - 1;
        let parent = |id: &DeclarationId| self.all[id.index()].parent;
        let mut outer = std::iter::successors(Some(DeclarationId::from(last as u32)), parent);
        outer
            .find(|id| bytes.end <= self.all[id.index()].source.span.end)
            .unwrap_or(DeclarationId::FILE)
    }

    /// Says of each declaration what `matches` say of it, in `text`: its attributes, what it is,
    /// what it takes and returns, whether it is public, and test code.
    fn describe(&mut self, text: Text, matches: &Matches) {
        let types = ParamTypes::of(text, matches);
        // Several patterns may say the same: it is said once of a node.
        let mut once = HashSet::new();
        for (one, capture, node) in matches.said() {
            // `a, b int` are two parameters in one syntax: a parameter is known by its name.
            let subject = if capture == Capture::Param { one.get(Capture::Name) } else { None };
            let subject = subject.unwrap_or(node).id();
            let at = self.said_of(one, capture, node);
            let Some(at) = at.filter(|at| once.insert((*at, subject, capture))) else {
                continue;
            };
            let declaration = &mut self.all[at.index()];
            if capture.annotates() {
                declaration.source.lead = declaration.source.lead.min(point(node).line);
            }
            let signature = &mut declaration.signature;
            let flat = || text.flat(node);
            match capture {
                Capture::Attribute => declaration.attributes.push(flat()),
                Capture::Returns => signature.returns = Some(flat()),
                Capture::Implements | Capture::Derives => signature.implements.push(flat()),
                Capture::Param => signature.params.extend(types.param(text, one, node)),
                Capture::Owner => signature.owner = Some(flat()),
                Capture::Visibility(scope) => declaration.visibility = scope,
                Capture::StaticMethod => signature.is_static = true,
                Capture::Variadic => signature.variadic = true,
                Capture::Test => declaration.test = Test::All,
                _ => {}
            }
        }
    }

    /// A file exports its own binding even when the importer sees a different name.
    fn publish(&mut self, text: Text, matches: &Matches) {
        let names = ExportNames::read(text, matches);
        if names.values.is_empty() && names.types.is_empty() {
            return;
        }
        let bindings = matches.captured(Capture::ExportBinding);
        for id in bindings.filter_map(|(_, node)| self.by_node.get(&node.id())) {
            let item = &mut self.all[id.index()];
            if names.contains(item) {
                item.visibility = Visibility::Public;
            }
        }
    }

    /// The declaration `node`, captured as `capture` by `one`, says something of: the one the
    /// match says it is `@of`, the one an annotation stands before, or the one it is in.
    fn said_of(&self, one: &Match, capture: Capture, node: Node) -> Option<DeclarationId> {
        let declared = |node: Node| self.by_node.get(&node.id()).copied();
        match one.get(Capture::Of) {
            Some(of) => declared(of),
            None if capture.annotates() => {
                written_on(node, |node| self.declares(node)).and_then(declared)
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
        let mut joined: Vec<Declaration> = Vec::new();
        for mut one in std::mem::take(&mut self.all) {
            one.parent = one.parent.map(|parent| into[parent.index()]);
            let before = one.parent.and_then(|parent| last.get(&parent)).copied();
            let clause = |before: &DeclarationId| is_clause(&joined[before.index()], &one);
            if let Some(before) = before.filter(clause) {
                join(&mut joined[before.index()], one);
                into.push(before);
                continue;
            }
            let id = DeclarationId::from(joined.len() as u32);
            last.extend(one.parent.map(|parent| (parent, id)));
            joined.push(one);
            into.push(id);
        }
        self.all = joined;
        // A later clause's syntax declares the one it is part of now.
        let by_node = std::mem::take(&mut self.by_node).into_iter();
        self.by_node = by_node.map(|(node, id)| (node, into[id.index()])).collect();
    }

    /// Starts each declaration where the comments right above it start: each on lines of its own,
    /// the last on the line before it or its attributes, the others each on the line before the
    /// next.
    fn lead_with_comments(&mut self, text: Text, matches: &Matches) {
        let comments = matches.captured(Capture::Shape(Shape::Comment));
        let alone =
            comments.filter(|(_, comment)| text.starts_line(*comment) && text.ends_line(*comment));
        // The first line of each, by its last.
        let above: HashMap<Line, Line> = alone
            .map(|(_, comment)| lines(comment, comment))
            .map(|lines| (lines.last, lines.first))
            .collect();
        for one in &mut self.all[1..] {
            let lead = &mut one.source.lead;
            while let Some(first) = lead.previous().and_then(|line| above.get(&line)) {
                *lead = *first;
            }
        }
    }

    /// Says of each member which type it is of, where nothing else says: the one it is in.
    fn read_owners(&mut self) {
        for at in 1..self.all.len() {
            let parent = self.all[at].parent.map(|parent| &self.all[parent.index()]);
            let of = parent.filter(|parent| parent.kind.is_type() || parent.kind == Kind::Impl);
            let of = of.map(|of| of.name.clone());
            let owner = &mut self.all[at].signature.owner;
            *owner = owner.take().or(of);
        }
    }

    /// Says of each declaration the type of the project what it returns names, as `matches` say.
    fn read_makes(&mut self, text: Text, matches: &Matches) {
        for (_, name) in matches.captured(Capture::ReturnsOf) {
            let id = self.around(name);
            self.all[id.index()].signature.makes = Some(text.flat(name));
        }
    }

    /// Declarations start in source order. Two tests can share a line, so each enclosing
    /// declaration remembers the last test line it has already excluded.
    fn count_tests(&mut self) {
        let mut counted = HashMap::new();
        for at in 1..self.all.len() {
            let item = &self.all[at];
            let Some(parent) = item.parent else { continue };
            if self.all[parent.index()].is_test() {
                self.all[at].test = Test::All;
                continue;
            }
            if !item.is_test() {
                continue;
            }
            let lines = item.lines;
            let mut outer = Some(parent);
            while let Some(id) = outer {
                let declaration = &mut self.all[id.index()];
                let end = counted.entry(id).or_insert(0_u32);
                if let Test::Part(test) = &mut declaration.test {
                    let before = (*end).max(u32::from(lines.first).saturating_sub(1));
                    *test += u32::from(lines.last).saturating_sub(before);
                    *end = (*end).max(u32::from(lines.last));
                }
                outer = declaration.parent;
            }
        }
    }
}

impl From<Declarations> for Vec<Declaration> {
    fn from(declarations: Declarations) -> Self {
        declarations.all
    }
}

/// Local names in export lists and default exports, before renaming.
#[derive(Default)]
struct ExportNames<'a> {
    values: HashSet<&'a str>,
    types: HashSet<&'a str>,
}

impl<'a> ExportNames<'a> {
    fn read(text: Text<'a>, matches: &Matches) -> Self {
        let mut names = Self::default();
        for (one, name) in matches.captured(Capture::Export) {
            let set =
                if one.has(Capture::TypeExport) { &mut names.types } else { &mut names.values };
            set.insert(text.text(name));
        }
        names
    }

    fn contains(&self, item: &Declaration) -> bool {
        let name = item.name.as_str();
        let is_type = item.kind.is_type() || matches!(item.kind, Kind::TypeAlias | Kind::Module);
        self.values.contains(name) || is_type && self.types.contains(name)
    }
}

/// The name of the declaration at `at` of `regions`, as `text` writes it in the language
/// `definition` defines: without what it is written between, and without generic arguments. A
/// field without a name is called by its place: `.0`.
fn name(definition: &Definition, text: Text, regions: &[Region<Kind>], at: usize) -> String {
    let one = &regions[at];
    let place =
        || regions[..at].iter().filter(|other| other.parent == one.parent).count().to_string();
    let name = match one.found.get(Capture::Name) {
        Some(name) => text.text(name).to_owned(),
        None if one.meaning == Kind::Field => place(),
        None => String::new(),
    };
    definition.modules.plain(definition.query.unmarked(&name)).to_owned()
}

/// Whether `later` is a clause of the function `before` is.
fn is_clause(before: &Declaration, later: &Declaration) -> bool {
    let called = matches!(later.kind, Kind::Function | Kind::Method | Kind::Macro);
    let takes = later.signature.params.len() == before.signature.params.len();
    called && takes && before.kind == later.kind && before.name == later.name
}

/// Makes `later` a part of `one`, the clause before it.
fn join(one: &mut Declaration, mut later: Declaration) {
    one.lines.last = later.lines.last;
    one.attributes.append(&mut later.attributes);
    one.source.span.end = later.source.span.end;
}
