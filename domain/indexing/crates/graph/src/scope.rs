//! Where names mean something, and what they come to: a site, and where it leads.

mod lead;
mod site;
mod target;
mod whole;

pub(crate) use lead::{Lead, Passed};
pub(crate) use site::Site;
pub use target::{Origin, Target};
pub(crate) use whole::Whole;

/// The node all of `found` are: when they differ, none is certain.
pub(crate) fn only(mut found: impl Iterator<Item = u32>) -> Option<u32> {
    let first = found.next()?;
    found.all(|node| node == first).then_some(first)
}
