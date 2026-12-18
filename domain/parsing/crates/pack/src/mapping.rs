mod alias;
mod coverage;
mod location;
mod reference;

pub use alias::Alias;
pub use coverage::Coverage;
pub use location::Location;
pub use reference::Reference;

/// What a file says of names it gives to paths.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Mapping {
    /// The files it takes what it does not say itself from, the last before the others.
    pub extends: Vec<Reference>,
    /// The files that speak for parts of what is below it.
    pub references: Vec<Reference>,
    /// Where the targets of its aliases are from instead, and where a name is looked for that is
    /// none of them.
    pub base: Option<Location>,
    /// Its aliases, when it says them: of two that say as much of a name, the first is meant.
    pub aliases: Option<Vec<Alias>>,
    /// Which files it is for.
    pub coverage: Coverage,
}
