//! Receiver paths, reference forms and generic argument identity.

use crate::{
    Declaration, Types,
    resolve::{Environment, Site, type_named},
    unit::Units,
};
use lang::{
    DeclarationId, Language,
    unit::{
        declaration::Kind,
        locals::{Receiver, Space},
        reference::Role,
    },
};
use std::collections::HashSet;

/// The innermost borrow sets the order after dereferencing. Outer layers
/// give trait methods an earlier chance to accept the receiver.
#[derive(Clone, Copy)]
struct Borrows {
    inner: Receiver,
    depth: usize,
}

impl Borrows {
    const VALUE: Self = Self { inner: Receiver::Value, depth: 0 };

    fn parse(written: &str) -> Option<(Self, &str)> {
        let mut borrows = Self::VALUE;
        let mut ty = written.trim_start();
        while let Some(rest) = ty.strip_prefix('&') {
            let (form, inner) = borrowed(rest.trim_start())?;
            borrows.inner = form;
            borrows.depth += 1;
            ty = inner;
        }
        Some((borrows, ty))
    }

    fn wrap(self, form: Receiver) -> Self {
        let inner = if self.depth == 0 { form } else { self.inner };
        Self { inner, depth: self.depth + usize::from(form != Receiver::Value) }
    }

    fn earlier(self, other: Self, inherent: Receiver) -> bool {
        // At any dereference step the caller can add at most one borrow.
        if other.depth > 1 {
            return other.depth <= self.depth + 1 && other.inner == self.inner;
        }
        let rank = |form| match form {
            x if x == self.inner => 0,
            Receiver::Value => 1,
            Receiver::Shared => 2,
            Receiver::Mutable => 3,
        };
        rank(other.inner) < rank(inherent)
    }
}

/// The outer path and its arguments. A reference preserves the receiver, a
/// projection after generic arguments names a different type.
pub(super) struct Written<'a> {
    pub(super) path: &'a str,
    arguments: &'a str,
    borrows: Borrows,
}

impl<'a> Written<'a> {
    pub(super) fn outer(language: &Language, written: &'a str) -> Option<Self> {
        let (borrows, ty) = Borrows::parse(written)?;
        let path = language.definition.modules.plain(ty);
        if path == ty {
            return Some(Self { path, arguments: "", borrows });
        }
        let arguments = arguments(&ty[path.len()..])?;
        Some(Self { path: path.trim_end(), arguments, borrows })
    }
}

fn borrowed(mut ty: &str) -> Option<(Receiver, &str)> {
    if ty.starts_with('\'') {
        ty = ty.split_once(char::is_whitespace)?.1.trim_start();
    }
    Some(match ty.strip_prefix("mut ") {
        Some(rest) => (Receiver::Mutable, rest.trim_start()),
        None => (Receiver::Shared, ty),
    })
}

fn arguments(suffix: &str) -> Option<&str> {
    let rest = suffix.strip_prefix('<')?;
    let arguments = rest.strip_suffix('>')?;
    if text::parts(rest, '>', &[('<', '>')]).next()? != arguments {
        return None;
    }
    Some(arguments.trim().trim_end_matches(',').trim_end())
}

/// The contract may be external. Its local overrides still compete.
#[derive(Clone, Copy)]
pub(super) struct TraitImpl {
    pub(super) id: DeclarationId,
    pub(super) contract: Option<DeclarationId>,
    target: TraitTarget,
}

#[derive(Clone, Copy)]
enum TraitTarget {
    Known,
    Borrowed,
    Blanket(Borrows),
}

impl TraitImpl {
    pub(super) fn of(units: Units, node: &Declaration, types: &Types) -> Option<Self> {
        let contract = types.implemented.first()?.declaration();
        let target = if types.owner.is_some() {
            TraitTarget::Known
        } else {
            let locals = &units.locals[node.file.index()];
            let language = units.file(node.id).language.as_deref()?;
            let ty = Written::outer(language, locals.impl_owner(node.id)?)?;
            if ty.arguments.is_empty() && locals.holds(node.id, Space::Type, ty.path, 0) {
                TraitTarget::Blanket(ty.borrows)
            } else if ty.borrows.depth > 1 {
                // A nested reference can leave a borrow in the indexed impl name.
                TraitTarget::Borrowed
            } else {
                return None;
            }
        };
        Some(Self { id: node.id, contract, target })
    }

    /// Compare the method's receiver after substituting the trait impl's Self.
    pub(super) fn competes(
        self,
        env: &Environment,
        actual: Arguments,
        method: DeclarationId,
        chosen: DeclarationId,
    ) -> bool {
        let form = |id| env.units.locals[env.units.file_of(id).index()].receiver(id);
        let Some((method, inherent)) = form(method).zip(form(chosen)) else {
            return !matches!(self.target, TraitTarget::Borrowed)
                || self.arguments(env, actual.owner).is_some();
        };
        let borrows = actual.borrows;
        if borrows.depth <= 1 && inherent == borrows.inner {
            return false;
        }
        if let TraitTarget::Blanket(target) = self.target {
            let required = target.wrap(method);
            // A type parameter can itself stand for the remaining references.
            return required.depth <= borrows.depth || borrows.earlier(required, inherent);
        }
        let Some(other) = self.arguments(env, actual.owner) else {
            return matches!(self.target, TraitTarget::Known);
        };
        borrows.earlier(other.borrows.wrap(method), inherent) && !actual.excludes(env, other)
    }

    fn arguments<'a>(self, env: &Environment<'a>, owner: DeclarationId) -> Option<Arguments<'a>> {
        let locals = &env.units.locals[env.units.file_of(self.id).index()];
        Arguments::of(env, owner, self.id, locals.impl_owner(self.id)?)
    }
}

/// The arguments on the canonical type, in the scope that actually wrote them.
#[derive(Clone, Copy)]
pub(super) struct Arguments<'a> {
    pub(super) owner: DeclarationId,
    borrows: Borrows,
    at: DeclarationId,
    text: &'a str,
}

impl<'a> Arguments<'a> {
    /// A borrowed alias can have arguments of its own. Only the final target's
    /// arguments describe the receiver. Never substitute into a generic alias.
    pub(super) fn of(
        env: &Environment<'a>,
        owner: DeclarationId,
        mut at: DeclarationId,
        mut written: &'a str,
    ) -> Option<Self> {
        let mut seen = HashSet::new();
        let mut borrows = Borrows::VALUE;
        loop {
            let language = env.units.file(at).language.as_deref()?;
            let ty = Written::outer(language, written)?;
            if ty.borrows.depth > 0 {
                borrows.inner = ty.borrows.inner;
                borrows.depth += ty.borrows.depth;
            }
            let id = type_named(env, at, ty.path)?;
            if id == owner {
                return Some(Self { owner, borrows, at, text: ty.arguments });
            }
            let alias = env.units.declaration(id);
            if alias.syntax.kind != Kind::TypeAlias || !seen.insert(id) {
                return None;
            }
            at = id;
            written = alias.syntax.signature.returns.as_deref()?;
        }
    }

    /// An implicit receiver takes its borrow from the enclosing method and
    /// its type arguments from that method's impl.
    pub(super) fn implicit(env: &Environment<'a>, site: Site<'a>, types: &[Types]) -> Option<Self> {
        let locals = &env.units.locals[env.units.file_of(site.from).index()];
        let (method, form) =
            site.upward().find_map(|node| Some((node, locals.receiver(node.id)?)))?;
        let first = site.file().declarations.start as usize;
        let owner = types[method.id.index() - first].owner?;
        let actual = Self::method(env, owner, method)?;
        Some(Self { borrows: actual.borrows.wrap(form), ..actual })
    }

    fn method(
        env: &Environment<'a>,
        owner: DeclarationId,
        method: &'a Declaration,
    ) -> Option<Self> {
        let scope = method.syntax.parent?;
        let locals = &env.units.locals[method.file.index()];
        let written = locals.impl_owner(scope).or(method.syntax.signature.owner.as_deref())?;
        Self::of(env, owner, scope, written)
    }

    pub(super) fn may_match(self, env: &Environment<'a>, method: &'a Declaration) -> bool {
        self.borrows.depth == 0
            && Self::method(env, self.owner, method).is_none_or(|other| !self.excludes(env, other))
    }

    fn parts(self) -> impl Iterator<Item = &'a str> {
        text::parts(self.text, ',', &[('<', '>'), ('(', ')'), ('[', ']'), ('{', '}')])
            .map(str::trim)
            .filter(|arg| !arg.is_empty())
    }

    /// The type names on the impl or alias itself, excluding its methods.
    fn names(self, units: Units<'_>) -> impl Iterator<Item = &str> {
        let node = units.declaration(self.at);
        let lines = node.syntax.lines;
        let refs = &units.links[node.file.index()].references;
        let first = refs.partition_point(|one| one.location.line < lines.first);
        refs[first..]
            .iter()
            .take_while(move |one| one.location.line <= lines.last && one.declaration <= self.at)
            .filter(move |one| one.declaration == self.at && one.role == Role::Type)
            .map(|one| one.name.text.as_str())
    }

    /// Only distinct, bare type parameters cover every instantiation. Additional
    /// names in the impl header can impose bounds we cannot check.
    fn blanket(self, units: Units) -> bool {
        let node = units.declaration(self.at);
        if self.text.is_empty() || node.syntax.kind != Kind::Impl {
            return false;
        }
        let locals = &units.locals[node.file.index()];
        let mut seen = HashSet::new();
        let free = self
            .parts()
            .all(|name| locals.holds(self.at, Space::Type, name, 0) && seen.insert(name));
        free && self.names(units).count() == seen.len() + 1 + node.syntax.signature.implements.len()
    }

    pub(super) fn applicable(
        self,
        env: &Environment<'a>,
        id: DeclarationId,
    ) -> Option<DeclarationId> {
        let method = env.units.declaration(id);
        // Within one impl even bounded type parameters have the same identity.
        if method.syntax.parent == Some(self.at) {
            return Some(id);
        }
        let expected = Self::method(env, self.owner, method)?;
        expected.accepts(env, self).then_some(id)
    }

    fn accepts(self, env: &Environment, actual: Self) -> bool {
        let expected = self.parts().count();
        let given = actual.parts().count();
        if self.blanket(env.units) {
            // Omitted trailing arguments can have defaults. An impl omitting
            // them cannot stand for an arbitrary explicit argument there.
            return given <= expected;
        }
        expected == given
            && self
                .parts()
                .zip(actual.parts())
                .all(|(left, right)| self.exact(env, actual.at, left, right))
    }

    /// Compare declared arguments by identity. A primitive has no type reference
    /// in the header. Two unresolved names alone do not establish equality.
    fn exact(self, env: &Environment, at: DeclarationId, left: &str, right: &str) -> bool {
        // A free lifetime on another impl can bind the caller's lifetime.
        let lifetime = |arg: &str| {
            arg.strip_prefix('\'').is_some_and(|name| name.chars().all(text::is_letter))
        };
        if lifetime(left) && lifetime(right) {
            return env.units.declaration(at).syntax.kind == Kind::Impl
                && left != "'static"
                && self.parts().filter(|&arg| arg == left).count() == 1;
        }
        let expected = type_named(env, self.at, left);
        let actual = type_named(env, at, right);
        if expected.is_some() || actual.is_some() {
            return expected == actual;
        }
        left == right
            && left.chars().all(text::is_letter)
            && !env.units.is_local(at, Space::Type, right, 0)
            && !self.names(env.units).any(|name| name == left)
    }

    /// Skip only a demonstrably different specialization. Generic bounds and
    /// unknown names are insufficient evidence to dismiss a competing method.
    fn excludes(self, env: &Environment, other: Self) -> bool {
        other.parts().zip(self.parts()).any(|(left, right)| {
            match (type_named(env, other.at, left), type_named(env, self.at, right)) {
                (Some(l), Some(r)) => distinct_types(env.units, l, r),
                (None, None) => {
                    left != right
                        && other.primitive(env.units, left)
                        && self.primitive(env.units, right)
                }
                _ => false,
            }
        })
    }

    fn primitive(self, units: Units, name: &str) -> bool {
        // Const arguments can have distinct spellings for the same value.
        const PRIMITIVES: &[&str] = &[
            "bool", "char", "str", "f32", "f64", "i8", "i16", "i32", "i64", "i128", "isize", "u8",
            "u16", "u32", "u64", "u128", "usize",
        ];
        PRIMITIVES.contains(&name) && !units.is_local(self.at, Space::Type, name, 0)
    }
}

/// A trait impl's specialization does not establish the caller's arguments.
/// An alias can fix them or forward a single parameter from the call.
pub(super) fn associated<'a>(
    env: &Environment<'a>,
    site: Site<'a>,
    owner: DeclarationId,
    method: &'a Declaration,
) -> Option<Arguments<'a>> {
    let actual = Arguments::method(env, owner, method)?;
    let scope = env.units.declaration(actual.at);
    let alias = scope.syntax.kind == Kind::TypeAlias;
    let locals = &env.units.locals[scope.file.index()];
    if actual.text.is_empty() || (alias && !locals.holds(scope.id, Space::Type, actual.text, 0)) {
        return Some(actual);
    }
    let parts = &site.file().pieces;
    let first = parts.partition_point(|part| part.span.start < site.at);
    let mut here = parts[first..].iter().take_while(|part| part.span.start == site.at);
    let call = here.find(|part| part.declaration == site.from && part.shape == crate::Shape::Call);
    let member = site.language.definition.modules.member();
    let written = if alias { scope.id } else { owner };
    if let Some(piece) = call
        && let Some((path, _)) = piece.text.rsplit_once(member)
        && let Some(ty) = Written::outer(site.language, path)
        && let Some(name) = ty.path.strip_suffix(member)
        && type_named(env, site.from, name) == Some(written)
        && !ty.arguments.is_empty()
        && ty.arguments.chars().all(text::is_letter)
    {
        return Some(Arguments { at: site.from, text: ty.arguments, ..actual });
    }
    alias.then_some(actual)
}

fn distinct_types(units: Units, left: DeclarationId, right: DeclarationId) -> bool {
    left != right
        && [left, right].into_iter().all(|id| units.declaration(id).syntax.kind != Kind::TypeAlias)
}
