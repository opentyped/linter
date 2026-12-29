//! Member resolution for calls through typed parameters.
use crate::{
    Declaration, Name, ParamType, Reference, Target, Types,
    resolve::{Environment, Resolution, Site},
    unit::Units,
};
use itertools::{Either, Itertools as _};
use lang::{
    DeclarationId, Language,
    unit::{declaration::Kind, locals::Space, reference::Role},
};
use relative_path::RelativePath;
use std::collections::HashMap;

mod aliases;
mod arguments;

pub(crate) use aliases::Aliases;
use arguments::{Arguments, TraitImpl};

/// A trait method can disprove an inherent link, even when inherited.
struct Competitor {
    implementation: TraitImpl,
    method: DeclarationId,
}

impl Competitor {
    fn precedes(
        &self,
        env: &Environment,
        site: Site,
        actual: Arguments,
        chosen: DeclarationId,
    ) -> bool {
        self.visible(env, site) && self.implementation.competes(env, actual, self.method, chosen)
    }

    fn visible(&self, env: &Environment, site: Site) -> bool {
        let implementation = env.units.declaration(self.implementation.id);
        let contract = self.implementation.contract;
        eligible(env, site, implementation)
            && eligible(env, site, env.units.declaration(self.method))
            && env.borders.sees(site.units.file_of(site.from), implementation.file)
            && contract.is_none_or(|id| visible(env, site, env.units.declaration(id)))
    }
}

type Members<'a> = HashMap<DeclarationId, HashMap<&'a str, DeclarationId>>;

/// Collect overrides and defaults by parent before pairing them with inherent methods.
#[derive(Default)]
struct MethodIndex<'a> {
    methods: Methods<'a>,
    members: Members<'a>,
    implementations: Vec<(Option<DeclarationId>, TraitImpl)>,
}

impl<'a> MethodIndex<'a> {
    fn record(&mut self, units: Units<'a>, node: &'a Declaration, types: &Types) {
        match node.syntax.kind {
            Kind::Impl => {
                if let Some(implementation) = TraitImpl::of(units, node, types) {
                    self.implementations.push((types.owner, implementation));
                }
            }
            Kind::Method if !node.syntax.signature.is_static => {
                self.method(units, node, types.owner);
            }
            _ => {}
        }
    }

    fn method(&mut self, units: Units, node: &'a Declaration, owner: Option<DeclarationId>) {
        let Some(id) = node.syntax.parent else { return };
        let parent = &units.declaration(id).syntax;
        let name = node.syntax.name.as_str();
        match parent.kind {
            // Trait declarations can include associated functions with no receiver.
            Kind::Trait if units.locals[node.file.index()].receiver(node.id).is_none() => {}
            Kind::Trait => self.member(id, name, node.id),
            Kind::Impl if !parent.signature.implements.is_empty() => self.member(id, name, node.id),
            _ => {
                let Some(owner) = owner else { return };
                let names = self.methods.inherent.entry(owner).or_default();
                names.entry(name).or_default().push(node.id);
            }
        }
    }

    fn member(&mut self, parent: DeclarationId, name: &'a str, method: DeclarationId) {
        self.members.entry(parent).or_default().entry(name).or_insert(method);
    }

    fn finish(mut self) -> Methods<'a> {
        for (owner, implementation) in self.implementations {
            self.methods.compete(owner, implementation, &self.members);
        }
        self.methods
    }
}

/// Blanket impls and nested references can require an owner check at the call.
#[derive(Default)]
pub(crate) struct Methods<'a> {
    inherent: HashMap<DeclarationId, HashMap<&'a str, Vec<DeclarationId>>>,
    override_owners: HashMap<DeclarationId, DeclarationId>,
    competing: HashMap<(Option<DeclarationId>, &'a str), Vec<Competitor>>,
}

impl<'a> Methods<'a> {
    pub(crate) fn new<'b>(units: Units<'a>, types: impl Iterator<Item = &'b Types>) -> Self {
        let mut index = MethodIndex::default();
        for (node, types) in units.declarations.iter().zip(types) {
            index.record(units, node, types);
        }
        index.finish()
    }

    fn compete(
        &mut self,
        owner: Option<DeclarationId>,
        implementation: TraitImpl,
        members: &Members<'a>,
    ) {
        let inherent = owner.and_then(|id| self.inherent.get(&id));
        if owner.is_some() && inherent.is_none() {
            return;
        }
        let empty = HashMap::new();
        let overrides = members.get(&implementation.id).unwrap_or(&empty);
        let defaults = implementation.contract.and_then(|id| members.get(&id)).unwrap_or(&empty);
        // Probe the smaller set to avoid expanding a large trait for every owner.
        let names = if let Some(own) = inherent
            && own.len() <= overrides.len() + defaults.len()
        {
            Either::Left(own.keys())
        } else {
            Either::Right(overrides.keys().chain(defaults.keys()).unique())
        };
        for &name in names {
            let chosen = overrides.get(name);
            let Some(&method) = chosen.or_else(|| defaults.get(name)) else { continue };
            if let Some(owner) = owner
                && chosen.is_some()
                && inherent.is_some_and(|own| own.contains_key(name))
            {
                self.override_owners.insert(method, owner);
            }
            let other = Competitor { implementation, method };
            self.competing.entry((owner, name)).or_default().push(other);
        }
    }

    /// A written path can name a trait override while an inherent method
    /// on the same type is indexed under a different alias.
    pub(crate) fn check_associated(&self, env: &Environment, site: Site, member: &mut Reference) {
        let Some(chosen) = member.target.declaration() else { return };
        let Some(&owner) = self.override_owners.get(&chosen) else { return };
        let method = env.units.declaration(chosen);
        let Some(actual) = arguments::associated(env, site, owner, method) else {
            member.target = Target::Unknown;
            return;
        };
        let candidates = &self.inherent[&owner][method.syntax.name.as_str()];
        let mut possible = candidates.iter().copied().filter(|&id| {
            let node = env.units.declaration(id);
            eligible(env, site, node) && actual.may_match(env, node)
        });
        let Some(first) = possible.next() else { return };
        member.target = if possible.next().is_none()
            && actual.applicable(env, first).is_some()
            && visible(env, site, env.units.declaration(first))
        {
            Resolution::Declaration(first).target(env.units)
        } else {
            Target::Unknown
        };
    }

    /// Direct lookup groups impls by name, before specialization and borrow order.
    pub(crate) fn check_member(
        &self,
        env: &Environment,
        site: Site,
        types: &[Types],
        member: &mut Reference,
    ) {
        let Some(chosen) = member.target.declaration() else { return };
        let syntax = &env.units.declaration(chosen).syntax;
        if syntax.kind != Kind::Method
            || syntax.signature.is_static
            || Arguments::implicit(env, site, types).is_some_and(|actual| {
                actual.applicable(env, chosen).is_none()
                    || self.contested(env, site, actual, chosen)
            })
        {
            member.target = Target::Unknown;
        }
    }

    fn contested(
        &self,
        env: &Environment,
        site: Site,
        actual: Arguments,
        chosen: DeclarationId,
    ) -> bool {
        let name = env.units.declaration(chosen).syntax.name.as_str();
        [Some(actual.owner), None]
            .into_iter()
            .filter_map(|owner| self.competing.get(&(owner, name)))
            .flatten()
            .any(|other| other.precedes(env, site, actual, chosen))
    }

    /// The method named by a selector on a parameter, when the receiver is known.
    pub(crate) fn parameter_method(
        &self,
        env: &Environment,
        site: Site,
        types: &[Types],
        one: &lang::Reference,
    ) -> Option<Reference> {
        let (name, method) = selector(site.language, one)?;
        let receiver = Receiver::of(site, types, name)?;
        let id = receiver.unique(env, site, self, method)?;
        if !visible(env, site, site.units.declaration(id)) {
            return None;
        }
        let target = Resolution::Declaration(id).target(env.units);
        let (from, line) = (site.from, one.location.line);
        let name = Name::new(&one.name.text);
        let test = site.units.declaration(from).test;
        Some(Reference {
            from,
            line,
            span: Some(one.location.span),
            name,
            target,
            test,
            imported: false,
            called: one.called,
        })
    }
}

/// Only a direct value selector can be resolved without following intermediate types.
fn selector<'a>(language: &Language, one: &'a lang::Reference) -> Option<(&'a str, &'a str)> {
    let separator = match one.role {
        Role::Selector if one.called => ".",
        Role::Value => language.definition.modules.member(),
        _ => return None,
    };
    let (name, method) = one.name.text.split_once(separator)?;
    (name != "_" && !method.contains(separator)).then_some((name, method))
}

/// The declared type identifies the method set. Its spelling retains the arguments.
#[derive(Clone, Copy)]
struct Receiver<'a> {
    owner: DeclarationId,
    written: Option<&'a str>,
}

impl<'a> Receiver<'a> {
    /// The type of a parameter that no local binding shadows at the selector.
    fn of(site: Site<'a>, types: &[Types], name: &str) -> Option<Self> {
        let from = site.units.declaration(site.from);
        let locals = &site.units.locals[from.file.index()];
        if locals.holds(from.id, Space::Value, name, site.at) {
            return None;
        }
        let params = &from.syntax.signature.params;
        let index = params.iter().position(|param| param.name == name)?;
        let first = site.file().declarations.start as usize;
        let ParamType::Of(id) = types[from.id.index() - first].params[index] else { return None };
        let written = params[index].written.as_ref().map(|ty| ty.text.as_str());
        Some(Self { owner: id, written })
    }

    /// Decide uniqueness after checking the impl's receiver, before visibility.
    fn unique(
        self,
        env: &Environment,
        site: Site,
        methods: &Methods,
        name: &str,
    ) -> Option<DeclarationId> {
        let candidates = methods.inherent.get(&self.owner)?.get(name)?;
        let included = |id: &DeclarationId| eligible(env, site, env.units.declaration(*id));
        let ids = candidates.iter().copied().filter(included);
        if !site.language.definition.modules.has_file_modules() {
            return ids.exactly_one().ok();
        }
        let actual = Arguments::of(env, self.owner, site.from, self.written?)?;
        let id = ids.filter_map(|id| actual.applicable(env, id)).exactly_one().ok()?;
        (!methods.contested(env, site, actual, id)).then_some(id)
    }
}

/// A test method participates only in the build that tests its own code.
fn eligible(env: &Environment, site: Site, method: &Declaration) -> bool {
    if !method.test {
        return true;
    }
    let caller = site.units.declaration(site.from);
    if !site.language.definition.modules.has_file_modules() {
        return site.file().test && env.modules.name(caller.file) == env.modules.name(method.file);
    }
    caller.test
        && (caller.file == method.file
            || test_root(env, caller).zip(test_root(env, method)).is_some_and(|(a, b)| a == b))
}

/// Separate programs and integration tests can import their own package's library.
/// Only modules sharing a known source root in the same package share its test methods.
fn test_root<'a>(env: &Environment<'a>, node: &Declaration) -> Option<(&'a str, String)> {
    let package = env.borders.of_file(node.file)?;
    let path = &env.units.file(node.id).path;
    let root = package.program(path).or_else(|| {
        let roots = package.manifest.layout.roots.iter();
        let inside = |root: &&String| RelativePath::new(path).starts_with(root);
        roots.filter(inside).max_by_key(|root| root.len()).cloned()
    })?;
    Some((&package.path, root))
}

/// Private methods stay inside their declaring module or package.
fn visible(env: &Environment, site: Site, method: &Declaration) -> bool {
    if method.syntax.is_public() {
        return true;
    }
    let from = site.units.file_of(site.from);
    if !site.language.definition.modules.has_file_modules() {
        return env.modules.name(from) == env.modules.name(method.file)
            && site.units.namespace(from) == site.units.namespace(method.file);
    }
    let here = Site::new(site.units, method.id, site.language);
    let caller = site.start(env.modules.name(from));
    let declared = here.start(env.modules.name(method.file));
    caller
        .zip(declared)
        .is_some_and(|(caller, declared)| RelativePath::new(&caller).starts_with(declared))
}
