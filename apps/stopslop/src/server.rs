//! Bind the local HTTP server and print its listening address.
use crate::api;
use anyhow::Result;
use download::Cache;
use error::Error;
use std::time::Duration;
use std::{
    io::{Error as IoError, ErrorKind},
    net::Ipv4Addr,
    path::Path,
};
use store::ui::{Address, Instance};
use tokio::net::TcpListener;

#[derive(clap::Args)]
pub(crate) struct Options {
    /// Local port. Use 0 to choose a free port automatically.
    #[arg(long, default_value_t = 0)]
    port: u16,
    #[arg(long, hide = true)]
    pub(super) managed: bool,
}

async fn acquire(root: &Path) -> Result<Instance> {
    for _ in 0..100 {
        if let Some(instance) = Instance::acquire(root)? {
            return Ok(instance);
        }
        tokio::time::sleep(Duration::from_millis(30)).await;
    }
    Err(Error::unavailable("the project UI is busy and has no valid address").into())
}

fn print(address: &Address, json: bool) -> Result<()> {
    let value = if json { serde_json::to_string(address)? } else { address.url().to_owned() };
    io::line(&mut std::io::stdout(), &value)?;
    Ok(())
}

pub(crate) fn serve(
    directory: &Path,
    cache: &Cache,
    Options { port, managed }: Options,
    json: bool,
) -> Result<()> {
    let root = workflow::root(directory)?;
    tokio::runtime::Builder::new_current_thread().enable_all().build()?.block_on(async {
        let mut lease = match acquire(&root).await? {
            Instance::Existing(address) => return print(&address, json),
            Instance::Owner(lease) => lease,
        };
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port))
            .await
            .map_err(|cause| bind_error(port, cause))?;
        let port = listener.local_addr()?.port();
        let router = api::router(root, cache.clone(), port)?;
        print(&lease.publish(port)?, json)?;
        let server = axum::serve(listener, router);
        if managed {
            // MCP keeps the pipe open for its lifetime, even if it never sends data.
            let eof = tokio::task::spawn_blocking(|| {
                std::io::copy(&mut std::io::stdin().lock(), &mut std::io::sink())
            });
            tokio::select! {
                result = server.into_future() => result?,
                result = eof => { result??; }
            }
        } else {
            server.await?;
        }
        Ok(())
    })
}

fn bind_error(port: u16, cause: IoError) -> Error {
    match cause.kind() {
        ErrorKind::AddrInUse if port != 0 => Error::unavailable(format!(
            "port {port} is in use. Run `stopslop ui --port 0` to choose a free port"
        )),
        ErrorKind::PermissionDenied => {
            Error::permission_denied(format!("permission denied opening UI port {port}"))
        }
        _ => Error::unavailable(format!("cannot start the local UI on port {port}")),
    }
    .caused_by(cause)
}
