//! Receiver paths, reference forms and generic argument identity.

use crate::{
    Declaration, Types,
    resolve::{Environment, type_named},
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

/// The outer path and its arguments. A reference preserves the receiver, a
/// projection after generic arguments names a different type.
pub(super) struct Written<'a> {
    pub(super) path: &'a str,
    arguments: &'a str,
    borrow: Option<Receiver>,
}

impl<'a> Written<'a> {
    pub(super) fn outer(language: &Language, written: &'a str) -> Option<Self> {
        let mut borrow = None;
        let mut ty = written.trim_start();
        while let Some(rest) = ty.strip_prefix('&') {
            let (form, inner) = borrowed(rest.trim_start())?;
            borrow = Some(form);
            ty = inner;
        }
        let path = language.definition.modules.plain(ty);
        if path == ty {
            return Some(Self { path, arguments: "", borrow });
        }
        let arguments = arguments(&ty[path.len()..])?;
        Some(Self { path: path.trim_end(), arguments, borrow })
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
    blanket: Option<Receiver>,
}

impl TraitImpl {
    pub(super) fn of(units: Units, node: &Declaration, types: &Types) -> Option<Self> {
        let contract = types.implemented.first()?.declaration();
        let blanket = blanket_receiver(units, node);
        (types.owner.is_some() || blanket.is_some()).then_some(Self {
            id: node.id,
            contract,
            blanket,
        })
    }

    fn target<'a>(self, env: &Environment<'a>, owner: DeclarationId) -> Option<Arguments<'a>> {
        let locals = &env.units.locals[env.units.file_of(self.id).index()];
        Arguments::of(env, owner, self.id, locals.impl_owner(self.id)?)
    }
}

/// Only a local type parameter, possibly borrowed, stands for any owner.
fn blanket_receiver(units: Units, node: &Declaration) -> Option<Receiver> {
    let locals = &units.locals[node.file.index()];
    if !locals.holds(node.id, Space::Type, &node.syntax.name, 0) {
        return None;
    }
    let language = units.file(node.id).language.as_deref()?;
    let ty = Written::outer(language, locals.impl_owner(node.id)?)?;
    (ty.path == node.syntax.name && ty.arguments.is_empty())
        .then_some(ty.borrow.unwrap_or(Receiver::Value))
}

/// The arguments on the canonical type, in the scope that actually wrote them.
#[derive(Clone, Copy)]
pub(super) struct Arguments<'a> {
    owner: DeclarationId,
    form: Receiver,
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
        let mut form = Receiver::Value;
        loop {
            let language = env.units.file(at).language.as_deref()?;
            let ty = Written::outer(language, written)?;
            form = ty.borrow.unwrap_or(form);
            let id = type_named(env, at, ty.path)?;
            if id == owner {
                return Some(Self { owner, form, at, text: ty.arguments });
            }
            let alias = env.units.declaration(id);
            if alias.syntax.kind != Kind::TypeAlias || !seen.insert(id) {
                return None;
            }
            at = id;
            written = alias.syntax.signature.returns.as_deref()?;
        }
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
        let first = refs.partition_point(|one| one.point.line < lines.first);
        refs[first..]
            .iter()
            .take_while(move |one| one.point.line <= lines.last && one.declaration <= self.at)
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
        free && self.names(units).count() == seen.len() + 1
    }

    pub(super) fn applicable(
        self,
        env: &Environment<'a>,
        id: DeclarationId,
    ) -> Option<DeclarationId> {
        let method = &env.units.declaration(id).syntax;
        let written = method.signature.owner.as_deref()?;
        let expected = Self::of(env, self.owner, method.parent?, written)?;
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

    /// Compare the method's receiver after substituting the trait impl's Self.
    pub(super) fn contested(
        self,
        env: &Environment<'a>,
        candidate: TraitImpl,
        method: DeclarationId,
        chosen: DeclarationId,
    ) -> bool {
        let form = |id| env.units.locals[env.units.file_of(id).index()].receiver(id);
        let Some((method, inherent)) = form(method).zip(form(chosen)) else { return true };
        if inherent == self.form {
            return false;
        }
        match candidate.blanket {
            Some(target) => self.blanket_precedes(target, method, inherent),
            None => candidate.target(env, self.owner).is_none_or(|other| {
                self.earlier(other.form, method, inherent) && !self.excludes(env, other)
            }),
        }
    }

    /// Both a value method on a borrowed type and a borrowed method on any
    /// type can borrow the parameter itself, even if it is already a reference.
    fn blanket_precedes(self, target: Receiver, method: Receiver, inherent: Receiver) -> bool {
        match (target, method) {
            (Receiver::Value, form) | (form, Receiver::Value) => {
                self.earlier(self.form, form, inherent)
            }
            _ => target == self.form,
        }
    }

    /// A borrow of an already borrowed Self is tried before dereferencing
    /// the parameter. An owned parameter cannot supply two borrows at once.
    fn earlier(self, target: Receiver, method: Receiver, inherent: Receiver) -> bool {
        let ((Receiver::Value, other) | (other, Receiver::Value)) = (target, method) else {
            return target == self.form;
        };
        let rank = |form| match form {
            x if x == self.form => 0,
            Receiver::Value => 1,
            Receiver::Shared => 2,
            Receiver::Mutable => 3,
        };
        rank(other) < rank(inherent)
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

fn distinct_types(units: Units, left: DeclarationId, right: DeclarationId) -> bool {
    left != right
        && [left, right].into_iter().all(|id| units.declaration(id).syntax.kind != Kind::TypeAlias)
}
