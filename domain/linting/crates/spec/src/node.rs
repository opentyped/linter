use std::{collections::BTreeMap, fmt::Display};

use config::{Config, Fraction, Value};
use kdl::{KdlEntry, KdlIdentifier, KdlNode, KdlValue};

use crate::{line::Line, refusal::Refusal};

/// A line of a spec with what it holds: its word, its arguments and properties, and the lines inside it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Node<'a> {
    /// It, as the KDL library has it.
    pub(crate) kdl: &'a KdlNode,
    /// The whole text it is in.
    pub(crate) text: &'a str,
}

impl<'a> Node<'a> {
    /// The word it starts with.
    pub(crate) fn word(self) -> &'a str {
        self.kdl.name().value()
    }

    /// Its line.
    pub(crate) fn line(self) -> Line {
        Line::at(self.text, self.kdl.span().offset())
    }

    /// It as written, with what is inside it.
    pub(crate) fn written(self) -> &'a str {
        let span = self.kdl.span();
        self.text.get(span.offset()..span.offset() + span.len()).unwrap_or_default().trim()
    }

    /// Where something can come after it in its text: at the end of its line, when only a comment is left there.
    pub(crate) fn end(self) -> usize {
        let span = self.kdl.span();
        let end = self.text[..span.offset() + span.len()].trim_end().len();
        let rest = self.text[end..].lines().next().unwrap_or_default();
        let comment = rest.trim().is_empty() || rest.trim_start().starts_with("//");
        if comment { end + rest.len() } else { end }
    }

    /// The lines inside it.
    pub(crate) fn inside(self) -> Vec<Self> {
        self.kdl.iter_children().map(|kdl| Self { kdl, text: self.text }).collect()
    }

    /// That it is wrong so, at its line.
    pub(crate) fn refuse(self, message: impl Display) -> Refusal {
        Refusal::new(self.line(), message)
    }

    /// Its arguments, all of them texts.
    ///
    /// # Errors
    ///
    /// When one is not.
    pub(crate) fn texts(self) -> Result<Vec<&'a str>, Refusal> {
        let arguments = self.kdl.entries().iter().filter(|entry| entry.name().is_none());
        let text = |entry: &'a KdlEntry| {
            let value = entry.value().to_string();
            entry.value().as_string().ok_or_else(|| {
                self.refuse(format!("`{}`: expected text, found {value}", self.word()))
            })
        };
        arguments.map(text).collect()
    }

    /// Its arguments, texts, one at least.
    ///
    /// # Errors
    ///
    /// When one is not a text, or there is none.
    pub(crate) fn paths(self) -> Result<Vec<&'a str>, Refusal> {
        let texts = self.texts()?;
        if texts.is_empty() {
            return Err(self.refuse(format!("`{}` names no path", self.word())));
        }
        Ok(texts)
    }

    /// The text of its property `reason`, which is not blank.
    ///
    /// # Errors
    ///
    /// When it has none, or one that is no text or blank.
    pub(crate) fn reason(self) -> Result<String, Refusal> {
        let reason = self.kdl.get("reason").and_then(KdlValue::as_string);
        let reason = reason.filter(|reason| !reason.trim().is_empty()).map(str::to_owned);
        reason.ok_or_else(|| self.refuse(format!("`{}` needs a reason", self.word())))
    }

    /// Nothing, when it has no property but of `keys`.
    ///
    /// # Errors
    ///
    /// With the first that is not.
    pub(crate) fn properties_only(self, keys: &[&str]) -> Result<(), Refusal> {
        let mut named = self.kdl.entries().iter().filter_map(KdlEntry::name);
        let other = named.find(|key| !keys.contains(&key.value()));
        let refuse = |key: &KdlIdentifier| {
            self.refuse(format!("`{}` has no property `{}`", self.word(), key.value()))
        };
        other.map_or(Ok(()), |key| Err(refuse(key)))
    }

    /// Nothing, when it has no property but of `keys`, and no line inside.
    ///
    /// # Errors
    ///
    /// With the first property that is not, or the first line inside.
    pub(crate) fn only(self, keys: &[&str]) -> Result<(), Refusal> {
        self.properties_only(keys)?;
        let inner = self.kdl.iter_children().next().map(|inner| inner.name().value().to_owned());
        inner.map_or(Ok(()), |inner| {
            Err(self.refuse(format!("`{}` has nothing inside it, not `{inner}`", self.word())))
        })
    }

    /// It as a rule reads it, with the lines inside it that `keep` keeps, and all inside those.
    ///
    /// # Errors
    ///
    /// When a value of it, or of a line inside, is none a rule reads, or a property is given twice.
    pub(crate) fn config(self, keep: &dyn Fn(Self) -> bool) -> Result<Config, Refusal> {
        let (mut arguments, mut properties) = (Vec::new(), BTreeMap::new());
        for entry in self.kdl.entries() {
            let value = value(entry).map_err(|message| self.refuse(message))?;
            let Some(key) = entry.name() else {
                arguments.push(value);
                continue;
            };
            if properties.insert(key.value().to_owned(), value).is_some() {
                return Err(self.refuse(format!(
                    "`{}` says `{}=` twice",
                    self.word(),
                    key.value()
                )));
            }
        }
        let inside = self.inside().into_iter().filter(|inner| keep(*inner));
        let inside = inside.map(|inner| inner.config(&|_| true)).collect::<Result<_, _>>()?;
        Ok(Config::new(self.word(), arguments, properties, inside))
    }
}

/// What `entry` gives a rule: a text, a whole number of 64 bits, a fraction, `#true` or `#false`.
///
/// # Errors
///
/// For `#null`, a number that is neither, and a type annotation.
fn value(entry: &KdlEntry) -> Result<Value, String> {
    if let Some(annotation) = entry.ty() {
        return Err(format!("`({})` is read by nothing: leave it out", annotation.value()));
    }
    let refused = || format!("{} is no whole number of 64 bits, nor a fraction", entry.value());
    Ok(match entry.value() {
        KdlValue::String(text) => Value::Text(text.clone()),
        KdlValue::Integer(number) => Value::Whole(i64::try_from(*number).ok().ok_or_else(refused)?),
        KdlValue::Float(number) => Value::Fraction(Fraction::new(*number).ok_or_else(refused)?),
        KdlValue::Bool(yes) => Value::Flag(*yes),
        KdlValue::Null => return Err("`#null` says nothing: leave it out".to_owned()),
    })
}
