//! The contract between a pack and the linter, `package.wit`, as wit-bindgen makes it, and the
//! makers and defaults a pack builds its records with. A pack names them by their interface:
//! `contract::aliases::Settings`.

pub use wit::opentyped::packages::{aliases, manifests};
#[doc(hidden)]
pub use wit::{Guest, export};

use self::{
    aliases::{Coverage, Settings},
    manifests::{
        Dependency, Fit, Layout, Linking, Manifest, Members, Name, Offers, Pattern, Reach,
        Replacement, Requirement, Source, Version, Visibility, Workspace,
    },
};
use crate::Line;

/// Made from `package.wit`.
#[doc(hidden)]
pub mod wit {
    #![allow(missing_docs, clippy::all, clippy::pedantic, clippy::mem_forget, reason = "generated")]

    wit_bindgen::generate!({
        additional_derives: [PartialEq, Eq],
        path: "../../package.wit",
        world: "pack",
        pub_export_macro: true,
        default_bindings_module: "pack::contract::wit",
    });
}

impl Default for Settings {
    /// What says nothing: it extends nothing, has no aliases, and is for all below it.
    fn default() -> Self {
        Self {
            extends: Vec::new(),
            references: Vec::new(),
            base: None,
            aliases: None,
            coverage: Coverage::default(),
        }
    }
}

impl Default for Coverage {
    /// All that is below the alias file, as when it says neither which files nor which globs.
    fn default() -> Self {
        Self { files: None, include: None, exclude: None }
    }
}

impl Manifest {
    /// One that says nothing but its `name`, by which code calls it too.
    #[must_use]
    pub fn named(name: Option<String>) -> Self {
        Self {
            called: name.clone(),
            name,
            version: Version::Unsaid,
            inherits: None,
            workspace: None,
            layout: Layout::default(),
            dependencies: Vec::new(),
            visibility: Visibility::Declared,
            replacements: Vec::new(),
        }
    }
}

impl Default for Layout {
    /// No source roots, programs or entries: a pack says those it has.
    fn default() -> Self {
        Self { roots: Vec::new(), programs: Vec::new(), entries: Vec::new() }
    }
}

impl Dependency {
    /// `package`, needed at `line`, from the registry, its versions not said, and called by its
    /// name.
    #[must_use]
    pub fn on(package: &str, line: Line) -> Self {
        Self {
            package: package.to_owned(),
            called: Name::Own(package.to_owned()),
            line: line.into(),
            requirement: Requirement::Unsaid,
            purpose: None,
            optional: false,
            source: Source::Registry,
            inherited: None,
        }
    }
}

impl Replacement {
    /// `by` in place of every version of its package, whether its own version fits or not.
    #[must_use]
    pub const fn of(by: Dependency) -> Self {
        Self { version: Version::Unsaid, when_fits: false, by }
    }
}

impl Version {
    /// The one `text` says, without the blanks around it; none when nothing is left, or there is
    /// no text.
    #[must_use]
    pub fn written(text: Option<&str>) -> Option<Self> {
        let text = text.map(str::trim).filter(|text| !text.is_empty());
        text.map(|text| Self::Said(text.to_owned()))
    }
}

impl Default for Version {
    /// None is said.
    fn default() -> Self {
        Self::Unsaid
    }
}

impl Requirement {
    /// The one `text` says, without the blanks around it; none when nothing is left, or there is
    /// no text.
    #[must_use]
    pub fn written(text: Option<&str>) -> Option<Self> {
        let text = text.map(str::trim).filter(|text| !text.is_empty());
        text.map(|text| Self::Said(text.to_owned()))
    }
}

impl Default for Requirement {
    /// None is said.
    fn default() -> Self {
        Self::Unsaid
    }
}

impl From<bool> for Fit {
    fn from(fits: bool) -> Self {
        if fits { Self::Yes } else { Self::No }
    }
}

impl Workspace {
    /// Of `members`, each used where its version fits; it offers nothing and replaces nothing,
    /// and what a member replaces is its own.
    #[must_use]
    pub const fn of(members: Members) -> Self {
        Self {
            members,
            linking: Linking::WhenFits,
            offers: Offers::Known(Vec::new()),
            replacements: Vec::new(),
            reach: Reach::Member,
        }
    }
}

impl Members {
    /// Its own directory, and those `patterns` take.
    pub fn of(patterns: impl IntoIterator<Item = Pattern>) -> Self {
        Self { root: true, patterns: patterns.into_iter().collect() }
    }

    /// The same, without its own directory, unless a pattern takes it.
    #[must_use]
    pub fn without_root(self) -> Self {
        Self { root: false, ..self }
    }
}

impl Pattern {
    /// `text` as a manager writes one: one after `!` leaves out.
    #[must_use]
    pub fn written(text: &str) -> Self {
        text.strip_prefix('!')
            .map_or_else(|| Self::Include(text.to_owned()), |glob| Self::Exclude(glob.to_owned()))
    }
}
