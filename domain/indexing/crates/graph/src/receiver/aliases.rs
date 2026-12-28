//! Canonical ownership of methods and typed parameters.

use super::arguments::Written;
use crate::{
    Declaration, ParamType, Types,
    resolve::{Environment, type_named},
};
use lang::{DeclarationId, Language, unit::declaration::Kind};
use std::collections::HashMap;

/// The owner behind each alias used by an impl or a typed parameter.
pub(crate) struct Aliases(HashMap<DeclarationId, Option<DeclarationId>>);

impl Aliases {
    pub(crate) fn new(env: &Environment) -> Self {
        let mut aliases = Self(HashMap::new());
        for file in env.units.files {
            let Some(language) = file.language.as_deref() else { continue };
            let modules = &language.definition.modules;
            if modules.scope.parameter_methods {
                aliases.record(env, language, env.units.declarations_of(file));
            }
        }
        aliases.collapse();
        aliases
    }

    /// A name must denote one type in its declaring scope, even through another alias.
    fn record(&mut self, env: &Environment, language: &Language, nodes: &[Declaration]) {
        let mut names = HashMap::new();
        for node in nodes {
            let syntax = &node.syntax;
            if syntax.kind != Kind::TypeAlias && !syntax.kind.is_type() {
                continue;
            }
            let key = (syntax.parent, syntax.name.as_str());
            if let Some(other) = names.insert(key, node.id) {
                self.0.insert(other, None);
                self.0.insert(node.id, None);
            } else if syntax.kind == Kind::TypeAlias && syntax.signature.returns.is_some() {
                // Distinct defined types have no alias target and own their methods.
                self.0.insert(node.id, alias_target(env, language, node));
            }
        }
    }

    /// Resolve each chain once. Taking a link leaves it unknown if the chain comes
    /// back to it, so every alias leading into a cycle also stays unknown.
    fn collapse(&mut self) {
        let starts: Vec<_> = self.0.keys().copied().collect();
        let mut chain = Vec::new();
        for start in starts {
            let mut target = Some(start);
            while let Some(id) = target
                && let Some(link) = self.0.get_mut(&id)
            {
                chain.push(id);
                target = link.take();
            }
            while let Some(id) = chain.pop() {
                self.0.insert(id, target);
            }
        }
    }

    /// Use the same identity for indexing a method and looking it up at a call.
    pub(crate) fn canonicalize(&self, declarations: &mut [Types]) {
        if self.0.is_empty() {
            return;
        }
        for types in declarations {
            types.owner = types.owner.and_then(|id| self.resolve(id));
            for param in &mut types.params {
                let ParamType::Of(id) = *param else { continue };
                *param = self.resolve(id).map_or(ParamType::Unknown, ParamType::Of);
            }
        }
    }

    fn resolve(&self, id: DeclarationId) -> Option<DeclarationId> {
        self.0.get(&id).copied().unwrap_or(Some(id))
    }
}

fn alias_target(
    env: &Environment,
    language: &Language,
    alias: &Declaration,
) -> Option<DeclarationId> {
    let written = alias.syntax.signature.returns.as_deref()?;
    let path = if language.definition.modules.has_file_modules() {
        Written::outer(language, written)?.path
    } else {
        written.strip_prefix('*').unwrap_or(written).trim_start()
    };
    type_named(env, alias.id, path)
}
