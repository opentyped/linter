//! What the kinds of declaration differ in, where the store asks.

use graph::Kind;

/// What can be called: who writes its name in a call may call it.
pub(crate) const CALLABLES: [Kind; 2] = [Kind::Function, Kind::Method];

/// What is a part of what holds it: who reaches it reaches that.
pub(crate) const MEMBERS: [Kind; 2] = [Kind::Field, Kind::EnumMember];

/// What holds others and is shown by them, and never by itself: a file is found by its path, and an impl by
/// nothing.
pub(crate) const CONTAINERS: [Kind; 2] = [Kind::File, Kind::Impl];
