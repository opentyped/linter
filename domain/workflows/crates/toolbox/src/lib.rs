//! One tool registry and authorization boundary for MCP and the local UI.
pub mod activity;
mod input;
pub use input::{decode_body, unknown_field};

mod tool;
pub use tool::Tool;

mod docs;
pub use docs::Docs;

mod annotations;
pub use annotations::{AnnotationReply, Annotations};

mod architecture;
mod catalog;
mod delegation;
mod design;
mod registry;
pub mod reply;
mod scope;
pub mod search;
pub use registry::{Toolbox, UI_START, validate_task_prose};
