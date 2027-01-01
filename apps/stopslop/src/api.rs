//! Register each operation once for both the local server and the CLI export.
mod assets;
mod design;
mod error;
mod extract;
mod middleware;
mod reply;
#[cfg(test)]
mod requests;
mod router;
mod routes;
mod server;
mod state;

pub(crate) use server::serve;

pub(crate) use router::openapi;
#[cfg(test)]
use router::router;
