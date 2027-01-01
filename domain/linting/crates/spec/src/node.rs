use std::{collections::BTreeMap, fmt::Display};

use kdl::{KdlEntry, KdlNode, KdlValue};
use position::LineIndex;
use serde::Serialize;
use setting::{Float, Setting, Value};

use crate::{keyword::Keyword, line::Line, mistake::Mistake};

/// A line of a spec with what it holds: its word, its arguments and properties, and the lines inside it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Node<'a> {
    /// It, as the KDL library has it.
    pub(crate) kdl: &'a KdlNode,
    /// The whole text it is in.
    pub(crate) text: &'a str,
    /// Offsets shared by all nodes of the document.
    pub(crate) lines: &'a LineIndex,
    /// Whether this spec declares a rule named `connect`.
    pub(crate) connect_rule: bool,
}

impl<'a> Node<'a> {
    /// The word it starts with.
    pub(crate) fn word(self) -> &'a str {
        self.kdl.name().value()
    }

    /// The keyword it starts with; none when it is a rule's name.
    pub(crate) fn keyword(self) -> Option<Keyword> {
        Keyword::resolve(self.word(), self.connect_rule)
    }

    /// Its line.
    pub(crate) fn line(self) -> Line {
        Line(self.lines.line_at(self.kdl.span().offset()))
    }

    /// It as written, with what is inside it.
    pub(crate) fn written(self) -> &'a str {
        let span = self.kdl.span();
        self.text[span.offset()..span.offset() + span.len()].trim()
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
    pub(crate) fn inside(self) -> impl Iterator<Item = Self> {
        self.kdl.iter_children().map(move |kdl| Self { kdl, ..self })
    }

    /// That it is wrong so, at its line.
    pub(crate) fn refuse(self, message: impl Display) -> Mistake {
        Mistake::new(self.line(), message)
    }

    /// What `reader` reads of it as a `Setting`, with all that is inside it. What is written there and never read
    /// is refused, as the `Setting` says it: a line inside one that takes none, too.
    ///
    /// # Errors
    ///
    /// When it is no line a rule could read, when `reader` refuses it, and when something is left unread.
    pub(crate) fn read<T>(
        self,
        reader: impl FnOnce(&Setting) -> Result<T, Mistake>,
    ) -> Result<T, Mistake> {
        self.spend(&self.setting(&|_| true)?, reader)
    }

    /// The same, of its own line alone: what is inside it is read apart.
    ///
    /// # Errors
    ///
    /// When it is no line a rule could read, when `reader` refuses it, and when something is left unread.
    pub(crate) fn read_own<T>(
        self,
        reader: impl FnOnce(&Setting) -> Result<T, Mistake>,
    ) -> Result<T, Mistake> {
        self.spend(&self.setting(&|_| false)?, reader)
    }

    /// What `reader` reads of `setting`, made of it; refused when it leaves something unread.
    fn spend<T>(
        self,
        setting: &Setting,
        reader: impl FnOnce(&Setting) -> Result<T, Mistake>,
    ) -> Result<T, Mistake> {
        let read = reader(setting)?;
        setting.unread().map_or(Ok(read), |unread| Err(self.refuse(unread)))
    }

    /// It as a rule reads it, with the lines inside it that `keep` keeps, and all inside those.
    ///
    /// # Errors
    ///
    /// When a value of it, or of a line inside, is none a rule reads, or a property is given twice.
    pub(crate) fn setting(self, keep: &dyn Fn(Self) -> bool) -> Result<Setting, Mistake> {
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
        let inside = self.inside().filter(|inner| keep(*inner));
        let inside = inside.map(|inner| inner.setting(&|_| true)).collect::<Result<_, _>>()?;
        Ok(Setting::new(self.word(), arguments, properties, inside))
    }
}

/// What `entry` gives a rule: a text, a whole number of 64 bits, a float, `#true` or `#false`.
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
        KdlValue::Integer(number) => {
            Value::Integer(i64::try_from(*number).ok().ok_or_else(refused)?)
        }
        KdlValue::Float(number) => Value::Float(Float::new(*number).ok_or_else(refused)?),
        KdlValue::Bool(yes) => Value::Flag(*yes),
        KdlValue::Null => return Err("`#null` says nothing: leave it out".to_owned()),
    })
}

/// A declaration, check or nested setting, with values formatted for display.
#[derive(Serialize, utoipa::ToSchema)]
#[schema(as = SpecNode)]
pub struct Statement {
    name: String,
    #[schema(value_type = u32)]
    line: position::Line,
    args: Vec<String>,
    props: BTreeMap<String, String>,
    #[schema(no_recursion)]
    children: Vec<Self>,
}

impl Node<'_> {
    pub(crate) fn statement(self) -> Result<Statement, Mistake> {
        let mut args = Vec::new();
        let mut props = BTreeMap::new();
        for entry in self.kdl.entries() {
            let value = display(entry.value());
            if let Some(key) = entry.name() {
                if props.insert(key.value().to_owned(), value).is_some() {
                    return Err(self.refuse(format!("duplicate property {key}")));
                }
            } else {
                args.push(value);
            }
        }
        let children = self.inside().map(Node::statement).collect::<Result<_, _>>()?;
        let name = self.word().to_owned();
        Ok(Statement { name, line: self.line().number(), args, props, children })
    }
}

fn display(value: &KdlValue) -> String {
    match value {
        KdlValue::String(text) => text.clone(),
        KdlValue::Bool(flag) => flag.to_string(),
        _ => value.to_string(),
    }
}
