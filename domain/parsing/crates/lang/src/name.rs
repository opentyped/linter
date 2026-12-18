//! What a file names: imports, paths, and the names it gives.

use std::{
    cmp::Reverse,
    collections::{HashMap, HashSet},
    ops::Range,
};

use tree_sitter::Node as Piece;

use crate::{
    definition::{Bare, Here},
    language::{Role, Space},
    outline::{Match, row},
    reader::Reader,
    specifier::Specifier,
};

/// What a file names, not looked up yet.
#[derive(Default)]
pub struct Names {
    /// Everything it names, in source order.
    pub named: Vec<Named>,
    /// Names the file gives to what it imports.
    pub bindings: Vec<Binding>,
    /// Names of a node's own, and the bytes where each is nothing else.
    pub locals: HashMap<(u32, Space, String), Vec<Range<usize>>>,
    /// What it calls things itself that it exports by another name.
    pub exports: HashMap<String, String>,
    /// Files it names by their path from its own directory, and where.
    pub files: Vec<(u32, u32, String)>,
    /// Modules right below it that are test code.
    pub tests: Vec<String>,
    /// The namespace or package it says it is in: when it says several, one is in the other.
    pub namespace: Option<String>,
    /// Each of those, whole, the outermost first: what is beside it in one it knows by its name.
    pub spaces: Vec<String>,
}

/// A path as written, and what it picks out of the file the path leads to.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Path {
    /// As written.
    pub text: String,
    /// What an import picks out of what that leads to.
    pub member: Option<String>,
    /// Whether it is from the root, whatever has its name nearer by.
    pub rooted: bool,
}

/// One place that names something.
pub struct Named {
    /// The node it is in.
    pub from: u32,
    /// Its line, from 1.
    pub line: u32,
    /// Its first byte.
    pub at: usize,
    /// What is named.
    pub path: Path,
    /// `None` for an import.
    pub space: Option<Space>,
    /// Whether it is an import of everything in there.
    pub all: bool,
    /// Whether it is test code, though what it is in is not.
    pub test: bool,
    /// What it is looked up from.
    pub stand: Stand,
    /// Of how many others it is, where that tells it from one of the same name.
    pub arity: Option<usize>,
}

/// Where a name stands to the node it is in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Stand {
    /// In it.
    #[default]
    Inside,
    /// In something given there, whose members come first: only a type says which those are.
    Given,
    /// In what that extends: it is meant as outside of the node.
    Outside,
}

/// What an import makes known.
pub enum Gives {
    /// What it imports, by this name.
    Name(String),
    /// What it imports, by the name only the imported file says.
    Inside,
    /// Everything in what it imports, by its own names.
    All,
}

/// An import, and what it gives a name to.
pub struct Binding {
    /// The node that imports it.
    pub within: u32,
    /// What it makes known.
    pub gives: Gives,
    /// What it imports.
    pub path: Path,
    /// What it leaves out, when it imports everything.
    pub but: Vec<String>,
    /// Whether who imports the file has it too.
    pub passed: bool,
    /// Whether every file of the package has it.
    pub shared: bool,
}

impl Named {
    /// `path`, imported in `from`.
    const fn import(from: u32, line: u32, at: usize, path: Path) -> Self {
        let (all, test, stand) = (false, false, Stand::Inside);
        Self { from, line, at, path, space: None, all, test, stand, arity: None }
    }
}

impl Names {
    /// The same, when the file's first node is `first` rather than 0.
    #[must_use]
    pub fn after(mut self, first: u32) -> Self {
        self.named.iter_mut().for_each(|named| named.from += first);
        self.bindings.iter_mut().for_each(|binding| binding.within += first);
        self.files.iter_mut().for_each(|(from, ..)| *from += first);
        self.locals = self
            .locals
            .into_iter()
            .map(|((node, space, name), bytes)| ((first + node, space, name), bytes))
            .collect();
        self
    }
}

/// Finds what a file names.
pub(crate) struct Namer<'r, 'a> {
    pub(crate) reader: &'r Reader<'a>,
}

impl Namer<'_, '_> {
    /// Everything named, in source order.
    pub(crate) fn names(&self, matches: &[Match]) -> Names {
        let of = |role| all(matches, role);
        let nameless = self.reader.source.language.definition.imports.names.nameless.as_deref();
        let exported = |(one, own): (&Match, Piece)| {
            let name = one.get(Role::Alias).map(|alias| self.reader.source.text(alias));
            let name = name.or_else(|| one.get(Role::Nameless).and(nameless))?;
            Some((name.to_owned(), self.reader.source.text(own).to_owned()))
        };
        let separator = &self.reader.source.language.definition.imports.separator;
        let mut spaces: Vec<String> = Vec::new();
        // Where a file is in one namespace, the first is it.
        let nest = self.reader.source.language.definition.imports.here == Here::Nothing;
        let most = if nest { usize::MAX } else { 1 };
        for (_, syntax) in of(Role::Namespace).into_iter().take(most) {
            let outer =
                spaces.last().map(|outer| format!("{outer}{separator}")).unwrap_or_default();
            spaces.push(outer + &self.reader.source.line(syntax));
        }
        let mut names = Names {
            namespace: spaces.last().cloned(),
            spaces,
            locals: self.locals(matches),
            exports: of(Role::Export).into_iter().filter_map(exported).collect(),
            files: of(Role::File)
                .into_iter()
                .map(|(_, path)| {
                    (self.reader.around(path), row(path), self.reader.source.line(path))
                })
                .collect(),
            tests: of(Role::TestModule)
                .into_iter()
                .filter(|(_, name)| self.reader.is_tested(*name))
                .map(|(_, name)| self.reader.source.line(name))
                .collect(),
            ..Names::default()
        };
        for (one, syntax) in of(Role::Import) {
            self.import(one, syntax, &mut names);
        }
        let tokens = of(Role::Tokens).into_iter();
        names.named.extend(tokens.flat_map(|(_, tree)| self.tokens(tree)));
        names.named.extend(self.used(matches));
        names.named.sort_by_key(|named| named.at);
        names
    }

    /// The names each node gives to what is its own, and where they are known: in all of it, but
    /// for those of a statement they are known only after.
    fn locals(&self, matches: &[Match]) -> HashMap<(u32, Space, String), Vec<Range<usize>>> {
        let scope = |one: &Match| {
            let (since, until) = (one.get(Role::Since)?, one.get(Role::Until)?);
            Some((one.get(Role::Locals)?.byte_range(), since.end_byte()..until.end_byte()))
        };
        let mut scopes: Vec<(Range<usize>, Range<usize>)> =
            matches.iter().filter_map(scope).collect();
        scopes.sort_by_key(|(names, _)| names.start);
        let mut locals: HashMap<_, Vec<Range<usize>>> = HashMap::new();
        for (role, name) in matches.iter().flat_map(|one| &one.captures) {
            let Role::Local(space) = role else { continue };
            let before = scopes.partition_point(|(names, _)| names.start <= name.start_byte());
            let scope = before.checked_sub(1).map(|at| &scopes[at]);
            let scope = scope.filter(|(names, _)| name.end_byte() <= names.end);
            let known = scope.map_or(0..usize::MAX, |(_, known)| known.clone());
            let local = (self.reader.around(*name), *space, self.reader.source.line(*name));
            locals.entry(local).or_default().push(known);
        }
        locals
    }

    /// What code names, imports left out.
    fn used(&self, matches: &[Match]) -> Vec<Named> {
        let of = |role| all(matches, role);
        let mut used = Vec::new();
        let both =
            [Space::Value, Space::Type, Space::Member, Space::Near].into_iter().flat_map(|space| {
                of(Role::Reference(space))
                    .into_iter()
                    .map(move |(one, syntax)| (space, one, syntax))
            });
        let mut references: Vec<(Space, &Match, Piece)> = both.collect();
        references.sort_by_key(|(_, one, syntax)| {
            let bytes = one.bytes(*syntax);
            (bytes.start, Reverse(bytes.end))
        });
        // Of one that patterns see less and more of, the most counts.
        references.dedup_by_key(|(.., syntax)| syntax.id());
        let captured: HashSet<usize> = references.iter().map(|one| one.2.id()).collect();
        // Where a name is given, nothing is named by it.
        let given = matches.iter().flat_map(|one| &one.captures);
        let given = given.filter(|(role, _)| matches!(role, Role::Local(_)));
        let given: HashSet<usize> = given.map(|(_, name)| name.id()).collect();
        references.retain(|(.., syntax)| !given.contains(&syntax.id()));
        let bytes = |role| of(role).iter().map(|(_, it)| it.byte_range()).collect::<Vec<_>>();
        let (imports, own) = (bytes(Role::Import), bytes(Role::Given));
        let extended = bytes(Role::Implements);
        let mut end = 0;
        for (space, one, syntax) in references {
            let bytes = one.bytes(syntax);
            // `a::b` is inside `a::b::c`, and both are captured: the longest counts. Looking
            // up is slow, so only from inside another.
            let inside = bytes.end <= end;
            end = end.max(bytes.end);
            let part = || syntax.parent().is_some_and(|outer| captured.contains(&outer.id()));
            let holds =
                |import: &Range<usize>| import.start <= bytes.start && bytes.end <= import.end;
            if (inside && part()) || imports.iter().any(holds) {
                continue;
            }
            let stand = match space {
                _ if extended.iter().any(holds) => Stand::Outside,
                Space::Type => Stand::Inside,
                _ if own.iter().any(holds) => Stand::Given,
                _ => Stand::Inside,
            };
            used.push(Named { stand, ..self.reference(space, one, syntax) });
        }
        used
    }

    fn reference(&self, space: Space, one: &Match, syntax: Piece) -> Named {
        // `Wallet.open()` names `Wallet.open`, `Wallet<T>` names `Wallet`.
        let text = match one.get(Role::Arguments) {
            None if one.get(Role::Rest).is_some() => {
                self.reader.source.all[one.bytes(syntax)].to_owned()
            }
            arguments => self.reader.source.called(syntax, arguments),
        };
        let imports = &self.reader.source.language.definition.imports;
        let arity = imports.arity(&text);
        let text: String = imports.plain(&text).split_whitespace().collect();
        let (text, rooted) = imports.unrooted(text.trim_end_matches(imports.member()));
        let path = Path { text: text.to_owned(), member: None, rooted };
        Named {
            from: self.reader.around(syntax),
            line: row(syntax),
            at: syntax.start_byte(),
            path,
            space: Some(space),
            all: false,
            test: false,
            stand: Stand::Inside,
            arity,
        }
    }

    /// The paths directly in `tree`: names joined by the separator, two or more.
    fn tokens(&self, tree: Piece) -> Vec<Named> {
        let separator = self.reader.source.language.definition.imports.member();
        let (mut paths, mut path): (Vec<Vec<Piece>>, Vec<Piece>) = (Vec::new(), Vec::new());
        let mut joined = false;
        for token in tree.children(&mut tree.walk()) {
            let text = self.reader.source.text(token);
            let name = text.starts_with(|letter: char| letter.is_alphabetic() || letter == '_');
            if text == separator && !path.is_empty() {
                joined = true;
                continue;
            }
            if !joined {
                paths.push(std::mem::take(&mut path));
            }
            path.extend(Some(token).filter(|token| name && token.child_count() == 0));
            joined = false;
        }
        paths.push(path);
        let named = |path: &Vec<Piece>| {
            let text = path
                .iter()
                .map(|part| self.reader.source.text(*part))
                .collect::<Vec<_>>()
                .join(separator);
            let (from, line, at) =
                (self.reader.around(path[0]), row(path[0]), path[0].start_byte());
            let path = Path { text, member: None, rooted: false };
            let space = Some(Space::Type);
            let stand = Stand::Inside;
            Named { from, line, at, path, space, all: false, test: false, stand, arity: None }
        };
        paths.iter().filter(|path| path.len() > 1).map(named).collect()
    }

    fn import(&self, one: &Match, syntax: Piece, names: &mut Names) {
        let imports = &self.reader.source.language.definition.imports;
        let (from, line) = (self.reader.around(syntax), row(syntax));
        let text = self.reader.source.unmarked(&self.reader.source.line(syntax)).to_owned();
        let said = |role| one.get(role).map(|name| self.reader.source.text(name).to_owned());
        let nameless = one.get(Role::Nameless).and_then(|_| imports.names.nameless.clone());
        let (member, alias) = (said(Role::Name).or(nameless), said(Role::Alias));
        let (open, hidden) = (one.get(Role::Open).is_some(), self.reader.is_tested(syntax));
        // `a.{b => _, _}` is all of `a` but `b`.
        let (out, read): (Vec<_>, Vec<_>) =
            Specifier::read(&text, imports).into_iter().partition(|one| {
                one.alias.as_ref().is_some_and(|name| imports.names.all.contains(name))
            });
        let last = |path: &str| path.rsplit(imports.separator.as_str()).next().map(str::to_owned);
        let but = out.iter().filter_map(|one| last(&one.path));
        let left = one.captures.iter().filter(|(role, _)| *role == Role::But);
        let but: Vec<String> =
            but.chain(left.map(|(_, name)| self.reader.source.line(*name))).collect();
        let passed = imports.passes_on || one.get(Role::Passed).is_some();
        let shared = one.get(Role::Shared).is_some();
        for import in read {
            let mut parts = import.path.split(imports.separator.as_str()).map(str::to_owned);
            let name = alias.clone().or(import.alias).or_else(|| member.clone());
            let (text, rooted) = (import.path.clone(), import.rooted);
            let mut to = Path { text, member: member.clone(), rooted };
            let (all, path) = (import.all || open, to.clone());
            let at = syntax.start_byte();
            names.named.push(Named { all, test: hidden, ..Named::import(from, line, at, path) });
            let gives = match (name, imports.names.default) {
                _ if all => Gives::All,
                (Some(name), _) => Gives::Name(name),
                (None, Bare::Last) => Gives::Name(parts.last().unwrap_or_default()),
                (None, Bare::Inside) => Gives::Inside,
                (None, Bare::First) => {
                    to.text = parts.next().unwrap_or_default();
                    Gives::Name(to.text.clone())
                }
            };
            let but = if all { but.clone() } else { Vec::new() };
            names.bindings.push(Binding { within: from, gives, path: to, but, passed, shared });
        }
    }
}

/// Every match with a `role`, and the syntax in it.
fn all<'m, 't>(matches: &'m [Match<'t>], role: Role) -> Vec<(&'m Match<'t>, Piece<'t>)> {
    matches.iter().filter_map(|one| Some((one, one.get(role)?))).collect()
}
