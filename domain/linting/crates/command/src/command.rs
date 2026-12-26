use std::path::Path;

use anyhow::Result;
use arch::{Arch, catalog::Catalog};
use clap::Subcommand;
use download::Cache;
use host::Trust;
use schemars::JsonSchema;
use serde::Deserialize;
use spec::DigestMap;

use crate::{
    Output, accept, add, catalog, check, dependencies, describe::Descriptions, forget, format,
    gaps::Gaps, lock, overview::Overview, place::Placement, upgrade,
};

/// What can be done with a spec: asked alike by a person, as words, and by an agent, as JSON. What is for the
/// person to decide, as what is wrong may stay or what the spec names may be another, is marked a `decision`: an
/// agent is neither offered it nor has it done.
#[derive(Debug, Subcommand, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Command {
    /// Write an arch.spec to begin with, for the languages that are here, where there is none.
    Init {},
    /// Show the whole project at once: its layers, what each is for, how large it is and what it
    /// uses. Ask this first.
    Overview {},
    /// Show observed dependencies, allowed layers and order violations. A path includes incoming and outgoing references.
    Dependencies {
        /// An existing file or directory. Omit for the layer graph.
        path: Option<String>,
    },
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
        #[arg(long, default_value_t = most())]
        #[serde(default = "most")]
        max: usize,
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
        #[schemars(extend("decision" = true))]
        #[serde(default)]
        update: bool,
    },
    /// Accept all that is wrong now: later checks tell only what is new.
    #[schemars(extend("decision" = true))]
    Accept {},
    /// Forget the accepted problems that are gone.
    #[schemars(extend("decision" = true))]
    Forget {},
    /// Write arch.spec in the one form it has, and lock it again: what it says stays as it is.
    Fmt {},
    /// Have arch.spec name the rules and languages of the release this program is of, and lock it.
    #[schemars(extend("decision" = true))]
    Upgrade {},
}

/// An agent's check asks no rule that runs a program, unless it says so: the agent may have written that program.
const fn leave_programs() -> bool {
    true
}

/// How many lines of each kind of gap are shown at most: as many as are read at a glance.
const fn most() -> usize {
    100
}

impl Command {
    /// Does it in the repository `directory` is in. Downloads are kept in `cache`.
    ///
    /// # Errors
    ///
    /// When it cannot be done: that is no finding.
    pub fn run(&self, directory: &Path, cache: &Cache) -> Result<Output> {
        let open = || Arch::open(directory, cache);
        Ok(match self {
            Self::Init {} => Output::Message(
                Arch::init(directory, &Catalog::released()?, cache)?.text().to_owned(),
            ),
            Self::Overview {} => Output::Overview(Overview::of(&open()?)?),
            Self::Dependencies { path } => {
                Output::Message(dependencies::render(&open()?, path.as_deref())?)
            }
            Self::Place { path } => Output::Placement(Placement::of(&open()?, path)?),
            Self::Check { paths, no_run } => {
                let trust = if *no_run { Trust::Nothing } else { Trust::Programs };
                Output::Report(check::check(&open()?, paths, trust)?)
            }
            Self::Gaps { max } => Output::Gaps(Gaps::of(&open()?, *max)?),
            Self::Catalog {} => Output::Catalog(catalog::Lines::from(&Catalog::released()?)),
            Self::Describe { names } => {
                Output::Descriptions(Descriptions::of(directory, cache, names)?)
            }
            Self::Add { names } => Output::Addition(add::add(&mut open()?, names)?),
            Self::Lock { update } => {
                let arch = open()?;
                // Updated, nothing known is trusted: every module is fetched again.
                if *update {
                    arch.save(&arch.pin(&DigestMap::default())?)
                } else {
                    lock::relock(&arch)
                }?;
                Output::Message("locked".to_owned())
            }
            Self::Accept {} => Output::Message(accept::accept(&open()?)?),
            Self::Forget {} => Output::Message(forget::forget(&open()?)?),
            Self::Upgrade {} => Output::Message(upgrade::upgrade(directory, cache)?),
            Self::Fmt {} => Output::Message(format::format(&mut open()?)?),
        })
    }
}
