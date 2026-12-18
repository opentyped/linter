use std::path::Path;

use anyhow::Result;
use arch::{Arch, Catalog, Trust};
use clap::Subcommand;
use schemars::JsonSchema;
use serde::Deserialize;
use source::Cache;

use crate::{
    Answer, Decision, Max, accept, add::Addition, catalog, check, describe::Description, fmt,
    forget, gaps::Gaps, lock, overview::Overview, place::Placement, upgrade,
};

/// What can be done with a spec: asked alike by a person, as words, and by an agent, as JSON.
#[derive(Clone, Debug, Subcommand, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Command {
    /// Write an arch.spec to begin with, for the languages that are here, where there is none.
    Init {},
    /// Show the whole project at once: its layers, what each is for, how large it is and what it
    /// uses. Ask this first.
    Overview {},
    /// Say which layers a file is in, or would be, what it may use there and what it is held to. Ask
    /// before writing or moving one: it need not be there.
    Place {
        /// Its path.
        path: String,
    },
    /// Say what is not as the spec says, and was not accepted, and how to fix it. Ask after changing
    /// files.
    Check {
        /// Only what is wrong in these files or directories; everywhere without them.
        #[serde(default)]
        paths: Vec<String>,
        /// Ask no rule that runs a program: nothing of a repository nobody trusts yet runs.
        #[arg(long)]
        #[serde(default = "leave_programs")]
        no_run: bool,
    },
    /// Show what is left to describe: files that arch.spec has no place for, as whole directories,
    /// and what it says of nothing. What Git ignores is left out.
    Gaps {
        /// The most of each kind.
        #[arg(long, default_value_t)]
        #[serde(default)]
        max: Max,
    },
    /// List the rules and languages there are, each on one line.
    Catalog {},
    /// Say all that a rule or a language says of itself: what it is for, how arch.spec says it, and
    /// what it finds. Read it before writing its line.
    Describe {
        /// As the catalog or arch.spec calls them; `arch.spec` is how one is written.
        #[arg(required = true)]
        names: Vec<String>,
    },
    /// Have arch.spec name rules or languages of the catalog, so that its lines can use them.
    Add {
        /// As the catalog calls them.
        #[arg(required = true)]
        names: Vec<String>,
    },
    /// Accept arch.spec as it is now, and what modules it names that were not locked yet. Until then a
    /// changed one is refused.
    Lock {
        /// Ask every URL again, and take what it answers now.
        #[arg(long)]
        #[serde(default)]
        update: bool,
    },
    /// Accept all that is wrong now: later checks tell only what is new.
    Accept {},
    /// Forget the accepted problems that are gone.
    Forget {},
    /// Write arch.spec in the one form it has, and lock it again: what it says stays as it is.
    Fmt {},
    /// Have arch.spec name the rules and languages of the release this program is of, and lock it.
    Upgrade {},
}

/// An agent's check asks no rule that runs a program, unless it says so: the agent may have written that program.
const fn leave_programs() -> bool {
    true
}

impl Command {
    /// What of it is for the person to decide; nothing when all of it is for an agent too.
    #[must_use]
    pub const fn decision(&self) -> Option<Decision> {
        match self {
            Self::Accept {} => Some(Decision::Accept),
            Self::Forget {} => Some(Decision::Forget),
            Self::Upgrade {} => Some(Decision::Upgrade),
            Self::Lock { update: true } => Some(Decision::Update),
            _ => None,
        }
    }

    /// Does it in the repository `directory` is in. Downloads are kept in `cache`.
    ///
    /// # Errors
    ///
    /// When it cannot be done: that is no finding.
    pub fn run(&self, directory: &Path, cache: &Cache) -> Result<Answer> {
        let open = || Arch::open(directory, cache);
        Ok(match self {
            Self::Init {} => Answer::Message(
                arch::init(directory, &Catalog::released()?, cache)?.text().to_owned(),
            ),
            Self::Overview {} => Answer::Overview(Overview::of(&open()?)?),
            Self::Place { path } => Answer::Placement(Placement::of(&open()?, path)?),
            Self::Check { paths, no_run } => {
                let trust = if *no_run { Trust::Nothing } else { Trust::Programs };
                Answer::Report(check::check(&open()?, paths, trust)?)
            }
            Self::Gaps { max } => Answer::Gaps(Gaps::of(&open()?, *max)?),
            Self::Catalog {} => Answer::Catalog(
                Catalog::released()?.entries.iter().map(catalog::Line::from).collect(),
            ),
            Self::Describe { names } => {
                // One of a release can be asked of where there is no spec yet.
                let arch = Arch::find(directory, cache)?;
                let one = |name: &String| Description::of(arch.as_ref(), name);
                Answer::Descriptions(names.iter().map(one).collect::<Result<_>>()?)
            }
            Self::Add { names } => Answer::Addition(Addition::of(&mut open()?, names)?),
            Self::Lock { update } => {
                let arch = open()?;
                if *update { lock::update(&arch) } else { lock::relock(&arch) }?;
                Answer::Message("locked".to_owned())
            }
            Self::Accept {} => Answer::Message(accept::accept(&open()?)?),
            Self::Forget {} => Answer::Message(forget::forget(&open()?)?),
            Self::Upgrade {} => Answer::Message(upgrade::upgrade(directory, cache)?),
            Self::Fmt {} => Answer::Message(fmt::fmt(&mut open()?)?),
        })
    }
}
