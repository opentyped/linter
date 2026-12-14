//! `arch.view`: what was seen of a repository: its problems, what its layers use, and which
//! files belong together. It is kept beside the code, so that a later check can tell what is
//! new, and a review sees how the architecture moved.

mod text;
mod view;

pub use view::{Problem, View};
