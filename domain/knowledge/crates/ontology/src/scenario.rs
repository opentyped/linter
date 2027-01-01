//! Read observations for one simulation. A permission can change the action
//! seen by its prerequisites without copying or modifying the caller's data.
use std::borrow::Cow;

use serde_json::Value;

use crate::{Triple, norm};

pub(super) struct Scenario<'a> {
    inputs: &'a Value,
    action: Option<Value>,
}

impl<'a> Scenario<'a> {
    pub(super) fn new(inputs: &'a Value) -> Self {
        Self { inputs, action: None }
    }

    pub(super) fn for_action(&self, permission: &Triple) -> Option<Self> {
        self.inputs.as_object()?;
        let action = Value::String(permission.action());
        Some(Self { inputs: self.inputs, action: Some(action) })
    }

    fn get(&self, key: &str) -> Option<&Value> {
        match (key, &self.action) {
            ("action", Some(action)) => Some(action),
            _ => self.inputs.get(key),
        }
    }

    pub(super) fn includes(&self, triple: &Triple) -> bool {
        let terms = [
            ("subject", &triple.subject),
            ("predicate", &triple.predicate),
            ("object", &triple.object),
        ];
        let scope = self.inputs.get("scope");
        terms.into_iter().all(|(role, term)| {
            scope
                .and_then(|scope| scope.get(role))
                .is_none_or(|value| value.as_str().is_some_and(|name| norm(name) == norm(term)))
        })
    }

    pub(super) fn event(&self, name: &str) -> Option<bool> {
        if name.is_empty() {
            return Some(true);
        }
        self.inputs.get("events")?.get(name)?.as_bool()
    }

    pub(super) fn action_is(&self, name: &str) -> Option<bool> {
        if name.is_empty() {
            return Some(true);
        }
        Some(self.get("action")?.as_str()? == name)
    }

    /// Literal keys take precedence over a path through nested objects.
    fn entry(&self, path: &str) -> Option<&Value> {
        self.get(path).or_else(|| {
            let mut keys = path.split('.');
            let first = self.get(keys.next()?)?;
            keys.try_fold(first, Value::get)
        })
    }

    pub(super) fn field(&self, path: &str, unit: &str) -> Option<Cow<'_, str>> {
        let entry = self.entry(path)?;
        if !unit.is_empty() && entry.get("unit")?.as_str()? != unit {
            return None;
        }
        let value = entry.get("value").unwrap_or(entry);
        match value {
            Value::String(text) => Some(Cow::Borrowed(text)),
            Value::Bool(_) | Value::Number(_) => Some(Cow::Owned(value.to_string())),
            _ => None,
        }
    }
}
