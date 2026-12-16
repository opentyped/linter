//! The commands that show code.

use anyhow::Result;
use arch::Arch;
use clap::Subcommand;

use crate::{gaps, outline, overview, search};

/// Who asks in the terminal sees everything.
pub(crate) const ALL: outline::Sees<'static> = &|_| true;

#[derive(Subcommand)]
pub(crate) enum Look {
    /// Show the whole project at once: its layers, what each is for, how large it is and what it
    /// uses.
    Overview,
    /// Show what is left to describe: files that arch.spec has no place for, as whole directories,
    /// and what it says of nothing. What Git ignores is left out.
    Gaps,
    /// Find the code that is about something, in plain words: with what uses it and what it uses.
    Search {
        question: String,
        /// The most to answer.
        #[arg(long, default_value_t = search::MAX)]
        max: usize,
    },
    /// Find what is like one function or type: before another one is written, or two become one.
    Like {
        /// A name, or `path:name`.
        name: String,
        /// The most to answer.
        #[arg(long, default_value_t = search::MAX)]
        max: usize,
    },
    /// Show code without what is inside of it: files, and how what they declare is named, taken
    /// and returned.
    Outline {
        /// A file, a directory, or a layer as `sdk/graph`; everything when it is not said.
        at: Option<String>,
        /// Only what can be named from outside.
        #[arg(long)]
        public: bool,
    },
}

impl Look {
    pub(crate) fn answer(&self, arch: &Arch) -> Result<String> {
        match self {
            Self::Overview => overview::answer(arch, ALL),
            Self::Gaps => gaps::answer(arch, usize::MAX, ALL),
            Self::Outline { at, public } => {
                outline::answer(arch, at.as_deref(), *public, None, ALL)
            }
            Self::Search { question, max } => search::about(arch, question, *max, ALL),
            Self::Like { name, max } => search::like(arch, name, *max, ALL),
        }
    }
}
