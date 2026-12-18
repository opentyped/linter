use crate::Value;

/// What is wrong in a line of the spec, before the line is named.
#[derive(Debug)]
pub(crate) enum Fault {
    /// An argument that is no text, where texts are asked for: the first.
    NotText(Value),
    /// Arguments that are not one, where one text is asked for.
    NotOne,
    /// A property written, that is not of the kind asked for: its key, and what serde says of it.
    WrongKind { key: String, error: serde_json::Error },
    /// A property not written, that has to be: its key.
    MissingProperty(String),
    /// Arguments never asked for: the first.
    UnreadArgument(Value),
    /// A property never asked for: its key.
    UnreadProperty(String),
    /// Lines inside never asked for: the name of the first.
    UnreadInside(String),
}
