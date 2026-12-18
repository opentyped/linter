//! Everything here for agents: what finds code, what holds it to its `arch.spec`, and who judges that, as
//! tools of the Model Context Protocol.

mod server;
mod tool;
mod toolbox;

use std::path::PathBuf;

use crate::toolbox::Toolbox;
use anyhow::Result;
use clap::Parser;
use download::Cache;
use rmcp::{ServiceExt as _, transport::stdio};

use crate::server::Server;

#[derive(Parser)]
#[command(version, about)]
struct Arguments {
    /// A directory of the repository.
    #[arg(long, short = 'C', default_value = ".")]
    directory: PathBuf,
    /// This is not started where the repository is: each call has to say where that is.
    #[arg(long)]
    anywhere: bool,
}

/// It ends when who asks does.
#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    let Arguments { directory, anywhere } = Arguments::parse();
    let directory = if anywhere { None } else { Some(directory.canonicalize()?) };
    let server = Server::new(Toolbox::new(directory, Cache::locate()?));
    server.serve(stdio()).await?.waiting().await?;
    Ok(())
}
