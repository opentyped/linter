//! The types of `rule.wit`, and how those of the graph, the spec and manifests become them.

use anyhow::Result;
use graph::File;
use spec::{Chain, Check, Name};

use self::opentyped::linter::{
    code::{Kind, Shape},
    files::{Level, Place},
    packages::{Dependency, Purpose, Source, Version},
};
use crate::{layout::Layout, repository::Repository};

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
twin!(spec::Level => Level: Std, External, Domain, Entrypoint);
twin!(packaging::Purpose => Purpose: Use, Build, Peer, Development, Indirect);

impl From<spec::Place> for Place {
    fn from(place: spec::Place) -> Self {
        Self {
            layer: place.layer.to_string(),
            instance: place.instance.into(),
            level: place.level.map(Level::from),
        }
    }
}

impl From<&packaging::Requirement> for Version {
    fn from(requirement: &packaging::Requirement) -> Self {
        match requirement {
            packaging::Requirement::Unsaid => Self::Unsaid,
            packaging::Requirement::Unknown => Self::Unknown,
            packaging::Requirement::Said(range) => Self::Is(range.clone()),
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

/// What one check covers: the request its rule is asked with.
impl Request {
    /// What `check` covers in `repository`, laid out in `layout`: the files of its layer, or
    /// all.
    pub(crate) fn new(check: &Check, repository: &Repository, layout: &Layout) -> Result<Self> {
        let chain = check.chain();
        let (layers, depth) = (repository.spec.layers(), chain.names().len());
        let outer: Chain = chain.names().iter().take(depth.saturating_sub(1)).cloned().collect();
        let named = |chains: Vec<Chain>| chains.iter().map(ToString::to_string).collect();
        let mut request = Self {
            config: serde_json::to_string(check.config())?,
            layers: chain.names().iter().map(Name::to_string).collect(),
            beside: named(layers.inside(&outer)),
            within: named(layers.inside(chain)),
            instances: Vec::new(),
            files: Vec::new(),
            sources: Vec::new(),
            untracked: Vec::new(),
        };
        for (at, file) in (0..).zip(&repository.graph.files) {
            let places = layout.of(at);
            if places.iter().map(|place| &place.layer).take(depth).eq(chain.names()) {
                // At the top, the instance is the root.
                let instance = depth
                    .checked_sub(1)
                    .map_or("", |innermost| places[innermost].instance.as_str());
                request.add(file, instance, repository);
            }
        }
        Ok(request)
    }

    /// Adds `file` of `repository`, in `instance` of the check's layer.
    fn add(&mut self, file: &File, instance: &str, repository: &Repository) {
        if !self.instances.iter().any(|one| one == instance) {
            self.instances.push(instance.to_owned());
        }
        self.files.push(file.path.clone());
        if repository.untracked.contains(&file.path) {
            self.untracked.push(file.path.clone());
        }
        if file.language.is_some() && !file.test {
            self.sources.push(file.path.clone());
        }
    }
}
