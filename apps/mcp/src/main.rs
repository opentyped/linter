//! Everything here for agents: what finds code, what holds it to its `stopslop.spec`, and who judges that, as
//! tools of the Model Context Protocol.

mod preload;
mod server;
mod ui;

use std::path::PathBuf;

use anyhow::Result;
use clap::Parser;
use download::Cache;
use rmcp::{ServiceExt as _, transport::stdio};
use toolbox::Toolbox;

use crate::server::Server;

#[derive(Parser)]
#[command(version, about)]
struct Arguments {
    /// A directory of the repository.
    #[arg(long, short = 'C', default_value = ".")]
    directory: PathBuf,
    /// Pass the absolute project root as `directory`. For a claimed checkout,
    /// use `assignment` alone on project tools.
    #[arg(long)]
    anywhere: bool,
    /// Serve only one assignment already claimed by the harness in this project.
    #[arg(long, value_name = "ID", conflicts_with = "anywhere")]
    assignment: Option<String>,
}

/// It ends when who asks does.
#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    let _logs = toolbox::activity::init();
    let Arguments { directory, anywhere, assignment } = Arguments::parse();
    let cache = Cache::locate()?;
    let toolbox = if let Some(id) = assignment {
        Toolbox::assigned(&directory, cache, id)?
    } else {
        let fixed = if anywhere { None } else { Some(directory.canonicalize()?) };
        Toolbox::new(fixed, cache)
    };
    let server = Server::new(toolbox, (!anywhere).then_some(directory.as_path()));
    server.serve(stdio()).await?.waiting().await?;
    Ok(())
}
