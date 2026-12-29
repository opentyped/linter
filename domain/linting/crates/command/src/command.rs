use std::path::Path;

use anyhow::Result;
use arch::{Arch, PinPolicy, catalog::Catalog};
use clap::Subcommand;
use download::Cache;
use host::Trust;
use schemars::JsonSchema;
use serde::Deserialize;
use spec::{Lock, Stored as _};

use crate::{
    Output, add, catalog, check, dependencies, describe::Descriptions, format, gaps::Gaps,
    overview::Overview, place::Placement, upgrade,
};

/// Commands for a project spec. Operations marked `decision` require a person to choose
/// whether to change the pinned modules.
#[derive(Debug, Subcommand, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Command {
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
    /// Report current violations of the spec and how to fix them. Run after changing files.
    Check {
        /// Only what is wrong in these files or directories; everywhere without them.
        #[serde(default)]
        paths: Vec<String>,
        /// Ask no rule that runs a program: nothing of a repository nobody trusts yet runs.
        #[arg(long)]
        #[serde(default = "leave_programs")]
        no_run: bool,
    },
    /// Show what is left to describe: files that stopslop.spec has no place for, as whole directories,
    /// and what it says of nothing. What Git ignores is left out.
    Gaps {
        /// The most of each kind.
        #[arg(long, default_value_t = most())]
        #[serde(default = "most")]
        max: usize,
    },
    /// List the rules and languages there are, each on one line.
    Catalog {},
    /// Say all that a rule or a language says of itself: what it is for, how stopslop.spec says it, and
    /// what it finds. Read it before writing its line.
    Describe {
        /// As the catalog or stopslop.spec calls them; `stopslop.spec` is how one is written.
        #[arg(required = true)]
        names: Vec<String>,
    },
    /// Add missing languages or rules from the catalog to stopslop.spec.
    ///
    /// Try `stopslop add python go nesting`.
    ///
    /// Apply rules to files or layers in the spec. Only a previously matching lock is refreshed.
    Add {
        /// Names from `stopslop catalog`.
        #[arg(required = true)]
        names: Vec<String>,
    },
    /// Lock the current stopslop.spec and pin any new modules. Checks require a matching lock.
    Lock {
        /// Ask every URL again, and take what it answers now.
        #[arg(long)]
        #[schemars(extend("decision" = true))]
        #[serde(default)]
        update: bool,
        /// Also write stopslop/stopslop.lock for CI. Share it with the matching spec.
        #[arg(long)]
        #[serde(default)]
        export: bool,
    },
    /// Format stopslop.spec. Refresh the lock only if formatting changes the file.
    Fmt {},
    /// Have stopslop.spec name the rules and languages of the release this program is of, and lock it.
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
            Self::Add { names } => Output::Addition(add::add(&open()?, names)?),
            Self::Lock { update, export } => {
                let policy = if *update { PinPolicy::Refresh } else { PinPolicy::Preserve };
                arch::lock(&open()?, policy, *export)?;
                Output::Message(if *export {
                    format!("locked and exported {}", Lock::FILE)
                } else {
                    "locked".to_owned()
                })
            }
            Self::Upgrade {} => Output::Message(upgrade::upgrade(directory, cache)?),
            Self::Fmt {} => Output::Message(format::format(&open()?)?),
        })
    }
}
