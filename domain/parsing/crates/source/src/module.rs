//! The modules a program loads, pinned by their SHA-256: where each is, and what was fetched of them.

mod location;
mod pin;
mod pins;

pub use self::{location::Location, pin::Pin, pins::PinMap};
