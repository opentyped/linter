//! Project-local workflow definitions and ordered, resumable assignments in stopslop/stopslop.db.
mod apply;
mod bootstrap;
mod catalog;
mod command;
mod database;
mod guidance;
mod progress;
mod question;
mod refusals;
mod run;
mod schema;
mod setup;

pub use catalog::{Catalog, Definition, Skill, Step, Task, Workflow};
pub use command::{Apply, Start};
pub use database::{Project, RunSummary, next_setup, root};
pub use guidance::guide_setup;
pub use progress::{Progress, Update};
pub use question::Question;
pub use refusals::invalid_run_id;
pub use run::{Item, Run};
pub use setup::Setup;
