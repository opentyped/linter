use std::{collections::BTreeMap, sync::OnceLock};

use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::{Refusal, Value, arguments::Arguments, fault::Fault, properties::PropertyMap};

/// One line of the spec as written, `name value… key=value… { lines inside }`, as its reader reads it. It
/// remembers what was read of it, so that what nobody read can be refused.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Setting {
    name: String,
    arguments: Arguments,
    properties: PropertyMap,
    inside: Vec<Self>,
    /// Set once the lines inside are asked for, and never taken back. A `OnceLock`, and not a `Cell`, as a line
    /// is shared by the threads that check; it is no part of the text, so a line read back has read nothing.
    #[serde(skip)]
    inside_asked: OnceLock<()>,
}

impl Setting {
    /// The line `name` with these parts.
    #[must_use]
    pub fn new(
        name: &str,
        arguments: Vec<Value>,
        properties: BTreeMap<String, Value>,
        inside: Vec<Self>,
    ) -> Self {
        let (arguments, properties) = (Arguments::from(arguments), PropertyMap::from(properties));
        Self { name: name.to_owned(), arguments, properties, inside, inside_asked: OnceLock::new() }
    }

    /// Its first word: `names`, `each`, `layer`.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Its arguments, as written.
    #[must_use]
    pub fn arguments(&self) -> &[Value] {
        self.arguments.values()
    }

    /// Its arguments, each a text.
    ///
    /// # Errors
    ///
    /// When one is not.
    pub fn texts(&self) -> Result<Vec<String>, Refusal> {
        self.arguments.texts().map_err(|fault| self.refuse(fault))
    }

    /// Its one argument, a text.
    ///
    /// # Errors
    ///
    /// When one is not a text, or there is not one.
    pub fn argument(&self) -> Result<String, Refusal> {
        self.arguments.one().map_err(|fault| self.refuse(fault))
    }

    /// Its property `key` as a `T`; what may be left out is an `Option`.
    ///
    /// # Errors
    ///
    /// When it is not a `T`, or not written and has to be.
    pub fn property<T: DeserializeOwned>(&self, key: &str) -> Result<T, Refusal> {
        self.properties.get(key).map_err(|fault| self.refuse(fault))
    }

    /// The lines inside it, in order.
    #[must_use]
    pub fn inside(&self) -> &[Self] {
        self.inside_asked.get_or_init(|| ());
        &self.inside
    }

    /// Of what is written in it, and in the lines inside, what was never asked for: the first. Nothing is
    /// ignored in silence.
    #[must_use]
    pub fn unread(&self) -> Option<Refusal> {
        if let Some(value) = self.arguments.unread() {
            return Some(self.refuse(Fault::UnreadArgument(value.clone())));
        }
        if let Some(key) = self.properties.unread() {
            return Some(self.refuse(Fault::UnreadProperty(key.to_owned())));
        }
        if let Some(inner) = self.inside.first().filter(|_| self.inside_asked.get().is_none()) {
            return Some(self.refuse(Fault::UnreadLine(inner.name.clone())));
        }
        self.inside.iter().find_map(Self::unread)
    }

    fn refuse(&self, fault: Fault) -> Refusal {
        Refusal::new(&self.name, fault)
    }
}

#[cfg(test)]
mod tests {
    use std::{collections::BTreeMap, error::Error};

    use super::{Refusal, Setting};
    use crate::{Float, Value};

    /// The line `name`, with `arguments` and `properties` and nothing inside.
    fn line(name: &str, arguments: &[Value], properties: &[(&str, Value)]) -> Setting {
        let properties = properties.iter().map(|(key, value)| ((*key).to_owned(), value.clone()));
        Setting::new(name, arguments.to_vec(), properties.collect(), Vec::new())
    }

    /// What is told of what was asked, when it is refused.
    fn told<T>(asked: Result<T, Refusal>) -> Option<String> {
        asked.err().map(|refusal| refusal.to_string())
    }

    #[test]
    fn what_is_not_read_is_refused() {
        let inner = line("inner", &[Value::Text("x".into())], &[]);
        let outer = Setting::new("outer", Vec::new(), BTreeMap::new(), vec![inner]);
        let unread = || outer.unread().map(|refusal| refusal.to_string());
        assert_eq!(unread().as_deref(), Some("`outer` has nothing inside it, not `inner`"));
        let inner = &outer.inside()[0];
        assert_eq!(unread().as_deref(), Some("`inner` takes no argument: \"x\""));
        assert_eq!(inner.argument().ok().as_deref(), Some("x"));
        assert_eq!(unread(), None);
    }

    #[test]
    fn of_properties_never_asked_for_the_first_by_key_is_told() {
        let names = line("names", &[], &[("max", Value::Integer(3)), ("cas", Value::Flag(true))]);
        let unread = names.unread().map(|refusal| refusal.to_string());
        assert_eq!(unread.as_deref(), Some("`names` has no property `cas`"));
    }

    #[test]
    fn arguments_are_judged_by_kind_then_by_count() {
        let text = |text: &str| Value::Text(text.into());
        let avoids = line("avoids", &[Value::Integer(3)], &[]);
        assert_eq!(told(avoids.texts()).as_deref(), Some("`avoids`: expected text, found 3"));
        let returns = line("returns", &[Value::Integer(3), Value::Integer(4)], &[]);
        assert_eq!(told(returns.argument()).as_deref(), Some("`returns`: expected text, found 3"));
        let each = line("each", &[text("fn"), text("x")], &[]);
        assert_eq!(told(each.argument()).as_deref(), Some("`each` takes one argument"));
        let returns = line("returns", &[], &[]);
        assert_eq!(told(returns.argument()).as_deref(), Some("`returns` takes one argument"));
    }

    #[test]
    fn a_property_left_out_is_none_or_asked_for() {
        let setting = line("lines", &[], &[]);
        assert_eq!(setting.property::<Option<u32>>("max").ok(), Some(None));
        assert_eq!(told(setting.property::<u32>("max")).as_deref(), Some("`lines` takes `max=`"));
    }

    #[test]
    fn a_property_of_another_kind_is_refused_and_read() {
        let lines = line("lines", &[], &[("max", Value::Text("forty".into()))]);
        let refused =
            "`lines`: `max` is something else: invalid type: string \"forty\", expected u32";
        assert_eq!(told(lines.property::<u32>("max")).as_deref(), Some(refused));
        assert!(lines.unread().is_none());
    }

    #[test]
    fn reads_back_from_its_text_as_written_with_nothing_read() -> Result<(), Box<dyn Error>> {
        let float = Value::Float(Float::new(2.0).ok_or("2.0 is finite")?);
        let values = vec![Value::Integer(2), Value::Text("a".into()), Value::Flag(true), float];
        let properties = BTreeMap::from([("max".to_owned(), Value::Integer(3))]);
        let inner = Setting::new("inner", Vec::new(), properties, Vec::new());
        let written = Setting::new("outer", values, BTreeMap::new(), vec![inner]);
        let shown: Vec<String> = written.arguments().iter().map(ToString::to_string).collect();
        assert_eq!(shown, ["2", "\"a\"", "#true", "2.0"]);
        assert_eq!(written.inside()[0].property::<u32>("max").ok(), Some(3));
        assert!(written.unread().is_none());
        let text = serde_json::to_string(&written)?;
        let read: Setting = serde_json::from_str(&text)?;
        assert_eq!(serde_json::to_string(&read)?, text);
        let unread = read.unread().map(|refusal| refusal.to_string());
        assert_eq!(unread.as_deref(), Some("`outer` takes no argument: 2"));
        Ok(())
    }
}
