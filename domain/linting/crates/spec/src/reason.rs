use std::fmt::{self, Display, Formatter};

use config::NoLevel;

/// What is wrong with a line of a spec, in the words and names of the line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Reason {
    /// It is no KDL: what the reader of KDL says.
    Kdl(String),
    /// `model`, which is not said since 0.1.4.
    Model,
    /// A word that is said at the top only, in a layer.
    Outside(String),
    /// A line that is not as its word takes it: how it is written.
    Usage(&'static str),
    /// A value that is not a text where one is taken: the word, and the value.
    NotText(String, String),
    /// A property a word does not read: the word, and the property.
    Property(String, String),
    /// A line inside one whose word takes none: the word, and that of the line inside.
    Inside(String, String),
    /// A line of paths without one: its word.
    NoPath(String),
    /// A line that lets something off without saying why, or with a blank reason: its word.
    Unexplained(String),
    /// A path that is no pattern.
    Pattern(String),
    /// A `run` with no command, or a blank one.
    NoCommand,
    /// A line inside a rule that is not `run`: its word.
    NotRun(String),
    /// A rule named by a word of the spec.
    OwnWord(String),
    /// What a layer is for, missing or blank, or only a level.
    NoText,
    /// A word where a level goes, that names none.
    Level(NoLevel),
    /// A language or an architect named twice: the word, and where it is.
    TwiceNamed(String, String),
    /// A rule declared twice.
    TwiceDeclared(String),
    /// A layer beside another of its name.
    TwiceLayer(String),
    /// A layer described twice.
    TwiceDescribed(String),
    /// A property given twice in one line: the word, and the property.
    TwiceProperty(String, String),
    /// `#null`, which says nothing.
    Null,
    /// A number that is no whole number in 64 bits, nor a fraction: as written.
    Number(String),
    /// A type annotation, which nothing reads.
    Annotation(String),
    /// A module whose line, where it goes, is not read as one: the line.
    NoPlace(String),
    /// A check whose rule is not declared.
    Undeclared(String),
}

impl Display for Reason {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            Self::Kdl(said) => f.write_str(said),
            Self::Level(no) => write!(f, "{no}"),
            Self::Model => f.write_str(
                "`model` is not said here since 0.1.4, as `search` has its own: remove it",
            ),
            Self::Outside(word) => write!(f, "`{word}` belongs outside every layer"),
            Self::Usage(usage) => f.write_str(usage),
            Self::NotText(word, value) => write!(f, "`{word}`: expected text, found {value}"),
            Self::Property(word, key) => write!(f, "`{word}` has no property `{key}`"),
            Self::Inside(word, inner) => write!(f, "`{word}` has nothing inside it, not `{inner}`"),
            Self::NoPath(word) => write!(f, "`{word}` names no path"),
            Self::Unexplained(word) => write!(f, "`{word}` needs a reason"),
            Self::Pattern(path) => write!(f, "`{path}` is not a path pattern"),
            Self::NoCommand => f.write_str("`run` takes the commands the rule may run"),
            Self::NotRun(word) => write!(f, "a rule may only be allowed to `run`, not `{word}`"),
            Self::OwnWord(name) => write!(f, "`{name}` is the spec's own word"),
            Self::NoText => f.write_str("describe <level> \"<what it is for>\""),
            Self::TwiceNamed(word, location) => write!(f, "{word} `{location}` is given twice"),
            Self::TwiceDeclared(name) => write!(f, "rule `{name}` is declared twice"),
            Self::TwiceLayer(name) => write!(f, "layer `{name}` is defined twice"),
            Self::TwiceDescribed(name) => write!(f, "`{name}` is described twice"),
            Self::TwiceProperty(word, key) => write!(f, "`{word}` says `{key}=` twice"),
            Self::Null => f.write_str("`#null` says nothing: leave it out"),
            Self::Number(number) => {
                write!(f, "{number} is no whole number of 64 bits, nor a fraction")
            }
            Self::Annotation(name) => write!(f, "`({name})` is read by nothing: leave it out"),
            Self::NoPlace(line) => {
                write!(f, "no place for `{line}`: write it where modules are named")
            }
            Self::Undeclared(name) => {
                write!(f, "no `rule \"{name}\" \"<url>\"` is declared: linter add {name}")
            }
        }
    }
}
