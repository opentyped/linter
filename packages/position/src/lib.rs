//! Where something is in a text, beside the standard library's `str`: the line it is on, from 1,
//! the byte it starts at, from 0, and the run of lines or bytes it covers.

mod line;
mod lines;
mod point;
mod span;
mod spans;

pub use line::Line;
pub use lines::Lines;
pub use point::Point;
pub use span::Span;
pub use spans::Spans;
