//! The contract a rule is built for: the types of `rule.wit`, and how those of the graph, the
//! spec and manifests become them.

mod request;

use spec::layer;

use self::opentyped::linter::{
    code::{Kind, Shape},
    files::{Instance, Level},
    packages::{Dependency, Purpose, Source, Version},
};

/// Made from `rule.wit`.
mod wit {
    #![allow(missing_docs, clippy::all, clippy::pedantic, reason = "generated")]

    wasmtime::component::bindgen!({
        path: "../../rule.wit",
        world: "opentyped:linter/rule",
    });
}

pub(crate) use wit::{Finding, Request, Rule, RulePre, opentyped};

/// An enum of `rule.wit` made from its twin read here, case for case; with `<=>`, each from the
/// other.
macro_rules! twin {
    ($home:ident::$from:ident => $to:ident: $($case:ident),+ $(,)?) => {
        impl From<$home::$from> for $to {
            fn from(one: $home::$from) -> Self {
                match one { $($home::$from::$case => Self::$case),+ }
            }
        }
    };
    ($home:ident::$from:ident <=> $to:ident: $($case:ident),+ $(,)?) => {
        twin!($home::$from => $to: $($case),+);
        impl From<$to> for $home::$from {
            fn from(one: $to) -> Self {
                match one { $($to::$case => Self::$case),+ }
            }
        }
    };
}

twin!(graph::Kind <=> Kind: File, Module, Class, Struct, Union, Interface, Trait, Impl, Enum,
    EnumMember, TypeAlias, Function, Method, Field, Constant, Variable, Macro);
twin!(graph::Shape => Shape: Branch, Arm, Match, Loop, Closure, Call, Return, Literal, Comment);
twin!(layer::Level => Level: Std, External, Domain, Entrypoint);
twin!(packaging::Purpose => Purpose: Use, Build, Peer, Development, Indirect);

impl From<layer::Instance> for Instance {
    fn from(instance: layer::Instance) -> Self {
        Self {
            layer: instance.layer.to_string(),
            path: instance.path.into(),
            level: instance.level.map(Level::from),
        }
    }
}

impl From<&packaging::Requirement> for Version {
    fn from(requirement: &packaging::Requirement) -> Self {
        match requirement {
            packaging::Requirement::Unsaid => Self::Unsaid,
            packaging::Requirement::Unknown => Self::Unknown,
            packaging::Requirement::Said(text) => Self::Is(text.clone()),
        }
    }
}

impl From<&packaging::Source> for Source {
    fn from(source: &packaging::Source) -> Self {
        match source {
            packaging::Source::Registry => Self::Registry,
            packaging::Source::Member => Self::Project,
            packaging::Source::Linked => Self::Together,
            packaging::Source::Local(path) => Self::Directory(path.clone()),
            packaging::Source::Address(address) => Self::Address(address.clone()),
            packaging::Source::Inherited(name) => Self::Inherited(name.clone()),
            packaging::Source::Unknown => Self::Unknown,
        }
    }
}

impl From<&packaging::Dependency> for Dependency {
    fn from(one: &packaging::Dependency) -> Self {
        Self {
            called: one.called.text().map(str::to_owned),
            renamed: matches!(one.called, packaging::Name::Given(_)),
            package: one.package.clone(),
            version: (&one.requirement).into(),
            purpose: one.purpose.map(Purpose::from),
            optional: one.optional,
            source: (&one.source).into(),
            inherited: one.inherited.clone(),
            line: one.line,
        }
    }
}
