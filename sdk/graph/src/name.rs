//! What a file names: imports, paths, and the names it gives.

use std::{cmp::Reverse, collections::HashSet, ops::Range};

use tree_sitter::Node as Piece;

use crate::{
    definition::Called,
    language::{Role, Space},
    outline::{Match, row},
    reader::Reader,
};

/// What a file names, not looked up yet.
#[derive(Default)]
pub(crate) struct Names {
    pub(crate) named: Vec<Named>,
    /// Names the file gives to what it imports.
    pub(crate) bindings: Vec<Binding>,
    /// Names of a node's own: inside it, they are nothing else.
    pub(crate) locals: HashSet<(u32, Space, String)>,
    /// Files it names by their path from its own directory, and where.
    pub(crate) files: Vec<(u32, u32, String)>,
    /// Modules right below it that are test code.
    pub(crate) tests: Vec<String>,
    /// The namespace or package it says it is in.
    pub(crate) namespace: Option<String>,
}

/// A path as written, and what it picks out of the file the path leads to.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Path {
    pub(crate) text: String,
    pub(crate) member: Option<String>,
}

pub(crate) struct Named {
    /// The node it is in.
    pub(crate) from: u32,
    pub(crate) line: u32,
    pub(crate) path: Path,
    /// `None` for an import.
    pub(crate) space: Option<Space>,
}

/// What an import makes known.
pub(crate) enum Gives {
    /// What it imports, by this name.
    Name(String),
    /// What it imports, by the name only the imported file says.
    Inside,
    /// Everything in what it imports, by its own names.
    All,
}

pub(crate) struct Binding {
    /// The node that imports it.
    pub(crate) within: u32,
    pub(crate) gives: Gives,
    pub(crate) path: Path,
}

impl Names {
    /// The same, when the file's first node is `first` rather than 0.
    pub(crate) fn after(mut self, first: u32) -> Self {
        self.named.iter_mut().for_each(|named| named.from += first);
        self.bindings.iter_mut().for_each(|binding| binding.within += first);
        self.files.iter_mut().for_each(|(from, ..)| *from += first);
        self.locals = self
            .locals
            .into_iter()
            .map(|(node, space, name)| (first + node, space, name))
            .collect();
        self
    }
}

impl Reader<'_> {
    /// Everything named, in source order.
    pub(crate) fn names(&self, matches: &[Match]) -> Names {
        let of = |role| {
            let all = matches.iter().filter_map(move |one| Some((one, one.get(role)?)));
            all.collect::<Vec<_>>()
        };
        let local = |(role, name): &(Role, Piece)| match role {
            Role::Local(space) => Some((self.around(*name), *space, self.line(*name))),
            _ => None,
        };
        let mut names = Names {
            namespace: of(Role::Namespace).first().map(|(_, syntax)| self.line(*syntax)),
            locals: matches.iter().flat_map(|one| &one.captures).filter_map(local).collect(),
            files: of(Role::File)
                .into_iter()
                .map(|(_, path)| (self.around(path), row(path), self.line(path)))
                .collect(),
            tests: of(Role::TestModule).into_iter().map(|(_, name)| self.line(name)).collect(),
            ..Names::default()
        };
        for (one, syntax) in of(Role::Import) {
            self.import(one, syntax, &mut names);
        }
        let both = [Space::Value, Space::Type, Space::Member].into_iter().flat_map(|space| {
            of(Role::Reference(space)).into_iter().map(move |(one, syntax)| (space, one, syntax))
        });
        let mut references: Vec<(Space, &Match, Piece)> = both.collect();
        references.sort_by_key(|(.., syntax)| (syntax.start_byte(), Reverse(syntax.end_byte())));
        let captured: HashSet<usize> = references.iter().map(|one| one.2.id()).collect();
        let imports: Vec<Range<usize>> =
            of(Role::Import).iter().map(|(_, syntax)| syntax.byte_range()).collect();
        let mut end = 0;
        for (space, one, syntax) in references {
            let bytes = syntax.byte_range();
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
            names.named.push(self.reference(space, one, syntax));
        }
        let tokens = of(Role::Tokens).into_iter();
        names.named.extend(tokens.flat_map(|(_, tree)| self.tokens(tree)));
        names.named.sort_by_key(|named| named.line);
        names
    }

    fn reference(&self, space: Space, one: &Match, syntax: Piece) -> Named {
        // `Wallet.open()` names `Wallet.open`, `Wallet<T>` names `Wallet`.
        let text = self.called(syntax, one.get(Role::Arguments));
        let text = text.split('<').next().unwrap_or_default();
        let text: String = text.split_whitespace().collect();
        let member = self.language.manifest.imports.member();
        let path = Path { text: text.trim_end_matches(member).to_owned(), member: None };
        Named { from: self.around(syntax), line: row(syntax), path, space: Some(space) }
    }

    /// The paths directly in `tree`: names joined by the separator, two or more.
    fn tokens(&self, tree: Piece) -> Vec<Named> {
        let separator = self.language.manifest.imports.member();
        let (mut paths, mut path): (Vec<Vec<Piece>>, Vec<Piece>) = (Vec::new(), Vec::new());
        let mut joined = false;
        for token in tree.children(&mut tree.walk()) {
            let text = self.text(token);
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
            let text = path.iter().map(|part| self.text(*part)).collect::<Vec<_>>().join(separator);
            let (from, line) = (self.around(path[0]), row(path[0]));
            Named { from, line, path: Path { text, member: None }, space: Some(Space::Type) }
        };
        paths.iter().filter(|path| path.len() > 1).map(named).collect()
    }

    fn import(&self, one: &Match, syntax: Piece, names: &mut Names) {
        let imports = &self.language.manifest.imports;
        let (from, line, text) = (self.around(syntax), row(syntax), self.line(syntax));
        let said = |role| one.get(role).map(|name| self.text(name).to_owned());
        let (member, alias) = (said(Role::Name), said(Role::Alias));
        let open = one.get(Role::Open).is_some();
        for import in imports.read(text.trim_matches(['"', '\'', '`'])) {
            let mut parts = import.path.split(imports.separator.as_str()).map(str::to_owned);
            let name = alias.clone().or(import.alias).or_else(|| member.clone());
            let mut to = Path { text: import.path.clone(), member: member.clone() };
            names.named.push(Named { from, line, path: to.clone(), space: None });
            let gives = match (name, imports.names.default) {
                _ if import.all || open => Gives::All,
                (Some(name), _) => Gives::Name(name),
                (None, Called::Last) => Gives::Name(parts.last().unwrap_or_default()),
                (None, Called::Inside) => Gives::Inside,
                (None, Called::First) => {
                    to.text = parts.next().unwrap_or_default();
                    Gives::Name(to.text.clone())
                }
            };
            names.bindings.push(Binding { within: from, gives, path: to });
        }
    }
}
