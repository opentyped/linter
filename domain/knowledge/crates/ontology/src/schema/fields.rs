//! Entity properties and relation roles have the same value rules.
//! Relation roles can select names from a list declared on either endpoint.
use super::property::{Property, PropertyKind};
use anyhow::{Context as _, Result, ensure};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

/// Check a name used to identify a domain object.
///
/// # Errors
/// The name is empty, has surrounding whitespace or contains control characters.
pub fn check_name(name: &str) -> Result<()> {
    ensure!(
        !name.is_empty() && name.trim() == name && !name.chars().any(char::is_control),
        "expected a name without surrounding spaces or control characters"
    );
    Ok(())
}

type Map<T> = BTreeMap<String, T>;

pub(super) struct Fields<'a, T> {
    local: &'a Map<T>,
    endpoints: Option<(&'a Map<T>, &'a Map<T>)>,
}

impl<'a, T> Fields<'a, T> {
    pub(super) const fn entity(local: &'a Map<T>) -> Self {
        Self { local, endpoints: None }
    }

    pub(super) const fn relation(local: &'a Map<T>, from: &'a Map<T>, to: &'a Map<T>) -> Self {
        Self { local, endpoints: Some((from, to)) }
    }

    fn get(&self, source: &str) -> Result<&T> {
        let field = match (self.endpoints, source.split_once('.')) {
            (Some((from, _)), Some(("from", name))) => from.get(name),
            (Some((_, to)), Some(("to", name))) => to.get(name),
            _ => self.local.get(source),
        };
        field.with_context(|| format!("missing field {source}"))
    }
}

impl Fields<'_, Property> {
    pub(super) fn validate(&self) -> Result<()> {
        for (key, spec) in self.local {
            check_name(key)?;
            spec.validate().with_context(|| format!("property {key}"))?;
            if let Some(source) = &spec.values_from {
                ensure!(
                    matches!(spec.kind, PropertyKind::List | PropertyKind::Text),
                    "{key} must be a list or text to select values"
                );
                self.list(key, source)?;
            }
            if let Some(other) = &spec.same_length_as {
                ensure!(spec.kind == PropertyKind::List, "{key} must be a list to compare length");
                self.list(key, other)?;
            }
        }
        Ok(())
    }

    fn list(&self, key: &str, source: &str) -> Result<()> {
        ensure!(source != key, "{key} cannot refer to itself");
        let target = self.get(source).with_context(|| format!("invalid source for {key}"))?;
        ensure!(target.kind == PropertyKind::List, "{key} requires a list at {source}");
        Ok(())
    }

    pub(super) fn check(&self, values: &Fields<'_, Value>) -> Result<()> {
        for (key, property) in self.local {
            ensure!(!property.required || values.local.contains_key(key), "missing property {key}");
        }
        for (key, value) in values.local {
            let spec = self.local.get(key).with_context(|| format!("unknown property {key}"))?;
            values.check_value(spec, value).with_context(|| format!("invalid {key}"))?;
        }
        Ok(())
    }
}

impl Fields<'_, Value> {
    fn list(&self, source: &str) -> Result<&[Value]> {
        self.get(source)?
            .as_array()
            .map(Vec::as_slice)
            .with_context(|| format!("expected a list at {source}"))
    }

    fn check_value(&self, spec: &Property, value: &Value) -> Result<()> {
        spec.accepts(value)?;
        if let Some(source) = &spec.values_from {
            let options = self.list(source)?;
            let names = value.as_array().map_or_else(|| std::slice::from_ref(value), Vec::as_slice);
            let mut used = BTreeSet::new();
            for name in names {
                ensure!(options.contains(name), "{name} is absent from {source}");
                ensure!(used.insert(name.as_str()), "duplicate selection {name}");
            }
        }
        if let Some(other) = &spec.same_length_as {
            let count = self.list(other)?.len();
            ensure!(
                value.as_array().is_some_and(|items| items.len() == count),
                "expected {count} entries to match {other}"
            );
        }
        Ok(())
    }
}
