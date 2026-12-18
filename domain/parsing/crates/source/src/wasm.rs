//! The WebAssembly modules a program runs, and the definitions of languages that name some of
//! them: where each is, what it must be, and the runtime they run in.

mod location;
mod pin;
mod pins;
pub mod runtime;

pub use self::{location::Location, pin::Pin, pins::PinMap};
