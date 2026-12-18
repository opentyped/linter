use std::collections::BTreeMap;

use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::{
    Refusal, Value, arguments::Arguments, fault::Fault, properties::PropertyMap, tick::Tick,
};

/// One line of the spec as written, `name value… key=value… { lines inside }`, as its reader reads it. It
/// remembers what was read of it, so that what nobody read can be refused.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Setting {
    name: String,
    arguments: Arguments,
    properties: PropertyMap,
    inside: Vec<Self>,
    #[serde(skip)]
    inside_read: Tick,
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
        Self { name: name.to_owned(), arguments, properties, inside, inside_read: Tick::default() }
    }

    /// Its first word: the outermost line's is its rule's.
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
        self.inside_read.set();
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
        if let Some(inner) = self.inside.first().filter(|_| !self.inside_read.is_set()) {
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
    use std::collections::BTreeMap;

    use super::Setting;
    use crate::{Float, Value};

    #[test]
    fn what_is_not_read_is_refused() {
        let inner =
            Setting::new("inner", vec![Value::Text("x".into())], BTreeMap::new(), Vec::new());
        let outer = Setting::new("outer", Vec::new(), BTreeMap::new(), vec![inner]);
        let unread = || outer.unread().map(|refusal| refusal.to_string());
        assert!(unread().is_some_and(|told| told.contains("nothing inside")));
        let inner = &outer.inside()[0];
        assert!(unread().is_some_and(|told| told.contains("`inner` takes no argument")));
        assert_eq!(inner.argument().ok().as_deref(), Some("x"));
        assert_eq!(unread(), None);
    }

    #[test]
    fn one_argument_is_exactly_one_text() {
        let texts = ["fn", "x"].map(|text| Value::Text(text.into())).to_vec();
        let each = Setting::new("each", texts, BTreeMap::new(), Vec::new());
        let refusal = each.argument().map_err(|refusal| refusal.to_string());
        assert_eq!(refusal, Err("`each` takes one argument".to_owned()));
    }

    #[test]
    fn a_property_left_out_is_none_or_asked_for() {
        let setting = Setting::new("lines", Vec::new(), BTreeMap::new(), Vec::new());
        assert_eq!(setting.property::<Option<u32>>("max").ok(), Some(None));
        let refusal = setting.property::<u32>("max").map_err(|refusal| refusal.to_string());
        assert_eq!(refusal, Err("`lines` takes `max=`".to_owned()));
    }

    #[test]
    fn reads_back_from_its_text_as_written_with_nothing_read() -> Result<(), serde_json::Error> {
        let float = Float::new(2.0).map(Value::Float);
        let values = [Value::Integer(2), Value::Text("a".into()), Value::Flag(true)];
        let properties = BTreeMap::from([("max".to_owned(), Value::Integer(3))]);
        let inner = Setting::new("inner", Vec::new(), properties, Vec::new());
        let values = values.into_iter().chain(float).collect();
        let written = Setting::new("outer", values, BTreeMap::new(), vec![inner]);
        assert_eq!(written.arguments().len(), 4);
        let text = serde_json::to_string(&written)?;
        let read: Setting = serde_json::from_str(&text)?;
        assert_eq!(serde_json::to_string(&read)?, text);
        let unread = read.unread().map(|refusal| refusal.to_string());
        assert_eq!(unread.as_deref(), Some("`outer` takes no argument: 2"));
        Ok(())
    }
}
