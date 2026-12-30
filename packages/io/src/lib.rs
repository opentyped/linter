//! Bounded reads beneath a directory and writes to a reader that may go away.
//!
//! ```
//! let mut output = Vec::new();
//! let delivered = io::line(&mut output, "build passed  \n").unwrap();
//! assert!(delivered);
//! assert_eq!(output, b"build passed\n");
//! ```

mod input;
mod line;
mod rooted;

pub use input::{InputError, read_input};
pub use line::{line, terminal_text, written};
pub use rooted::{RootedError, read_rooted};
