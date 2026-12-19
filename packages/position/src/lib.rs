//! Where something is in a text, beside the standard library's `str`: the line it is on, from 1,
//! the byte it starts at, from 0, and the run of lines or bytes it covers.

mod line;

pub use line::Line;
