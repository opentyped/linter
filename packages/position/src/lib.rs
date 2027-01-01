//! Locate text by line number or byte offset. Lines start at 1 and bytes start at 0.
//!
//! ```
//! let log = "ready\nconnecting\ntimeout\nretrying\ndone";
//! let context = position::Lines::around(3, 1);
//! let lines: Vec<_> = context.select(log).collect();
//! assert_eq!(lines, ["connecting", "timeout", "retrying"]);
//! ```

mod index;
mod line;
mod lines;
mod point;
mod span;
mod spans;

pub use index::LineIndex;
pub use line::Line;
pub use lines::Lines;
pub use point::Point;
pub use span::Span;
pub use spans::Spans;
