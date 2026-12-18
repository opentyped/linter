//! A module a program loads: where it is, and what it must be.

mod location;
mod pin;

pub use self::{
    location::Location,
    pin::{Pin, PinMap},
};
