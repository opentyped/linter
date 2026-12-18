use strum::{Display, EnumString};

use crate::section::Section;

/// A word of the spec's own, which no rule is called by. It is read from, and shown as, that word.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Display, EnumString)]
#[strum(serialize_all = "lowercase")]
pub(crate) enum Keyword {
    /// `language`: a language files are read in.
    Language,
    /// `architect`: an architect of the repository's own.
    Architect,
    /// `rule`: a rule checks are judged by.
    Rule,
    /// `ignore`: what is not looked at.
    Ignore,
    /// `tests`: what more is test code.
    Tests,
    /// `layer`: a part of the repository.
    Layer,
    /// `describe`: what a layer says of itself.
    Describe,
    /// `model`, which is not said since 0.1.4.
    Model,
}

impl Keyword {
    /// Whether it is said inside a layer.
    pub(crate) fn said_inside(self) -> bool {
        matches!(self, Self::Layer | Self::Describe)
    }

    /// Where a line of it goes in the one form, at the top. What is refused there is among the checks.
    pub(crate) fn section(self) -> Section {
        match self {
            Self::Language => Section::Languages,
            Self::Rule | Self::Architect => Section::Rules,
            Self::Tests | Self::Ignore => Section::Scopes,
            Self::Layer => Section::Layers,
            Self::Describe | Self::Model => Section::Checks,
        }
    }
}
