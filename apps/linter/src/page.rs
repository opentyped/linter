//! A page on this machine that shows a codebase: its files, how they depend and cluster, and what is
//! wrong with them. Each load looks at the code anew.

mod map;

use std::{io::Write, net::Ipv4Addr, path::Path};

use anyhow::{Context as _, Result, anyhow};
use arch::{Arch, Linter};
use download::Cache;
use host::Trust;
use include_dir::{Dir, include_dir};
use serde::Serialize;
use tiny_http::{Header, Method, Request, Response, Server};

use map::Map;

/// The page, as `npm run build` in `page` made it.
static PAGE: Dir = include_dir!("$CARGO_MANIFEST_DIR/page/dist");

/// Serves it on `port`, of the repository `directory` is in, until the program ends; where is told to `out`, and
/// served all the same when nobody reads it any more.
pub(crate) fn serve(
    directory: &Path,
    cache: &Cache,
    port: u16,
    out: &mut impl Write,
) -> Result<()> {
    Arch::open(directory, cache)?;
    let server = Server::http((Ipv4Addr::LOCALHOST, port));
    let server = server.map_err(|error| anyhow!("port {port}: {error}"))?;
    // Port 0 is any that is free.
    let port = server.server_addr().to_ip().context("it has no IP address")?.port();
    io::line(out, &format!("http://localhost:{port}"))?;
    for request in server.incoming_requests() {
        let open = || Arch::open(directory, cache);
        let answer = match request.url() {
            _ if !is_own(&request, port) => Answer::text(403, "this page is for this machine"),
            "/map.json" => Answer::json(open().and_then(|arch| Map::of(&arch))),
            // linter:allow once -- the page and its server each name the address between them
            "/problems.json" => {
                Answer::json(open().and_then(|arch| Linter::locked(&arch)?.check(Trust::Programs)))
            }
            path => Answer::page(path),
        };
        #[expect(clippy::let_underscore_must_use, reason = "who asked is gone: nobody to tell")]
        let _ = answer.send(request);
    }
    Ok(())
}

/// Whether `request` is a read by a page of this server. Another site can have a browser ask
/// here too, by a name of its own for this address: it gets nothing.
fn is_own(request: &Request, port: u16) -> bool {
    let host = request.headers().iter().find(|header| header.field.equiv("Host"));
    let own = [format!("localhost:{port}"), format!("127.0.0.1:{port}")];
    let host = host.is_some_and(|host| own.iter().any(|own| host.value.as_str() == own));
    host && *request.method() == Method::Get
}

struct Answer {
    kind: &'static str,
    status: u16,
    body: Vec<u8>,
}

impl Answer {
    fn text(status: u16, text: &str) -> Self {
        Self { kind: "text/plain; charset=utf-8", status, body: text.as_bytes().to_vec() }
    }

    fn json(value: Result<impl Serialize>) -> Self {
        match value.and_then(|value| Ok(serde_json::to_vec(&value)?)) {
            Ok(body) => Self { kind: "application/json", status: 200, body },
            Err(error) => Self::text(500, &format!("{error:#}")),
        }
    }

    /// The part of the page at `url`.
    fn page(url: &str) -> Self {
        let path = url.trim_start_matches('/');
        let path = if path.is_empty() { "index.html" } else { path };
        let kind = match path.rsplit('.').next() {
            Some("html") => "text/html; charset=utf-8",
            Some("css") => "text/css; charset=utf-8",
            Some("js") => "text/javascript; charset=utf-8",
            _ => "application/octet-stream",
        };
        match PAGE.get_file(path) {
            Some(file) => Self { kind, status: 200, body: file.contents().to_vec() },
            None if path == "index.html" => {
                Self::text(500, "the page is not built: run `npm run build` in apps/linter/page")
            }
            None => Self::text(404, "not here"),
        }
    }

    fn send(self, request: Request) -> Result<()> {
        let header = Header::from_bytes("Content-Type", self.kind);
        let header = header.map_err(|()| anyhow!("{} is no header", self.kind))?;
        let response = Response::from_data(self.body).with_status_code(self.status);
        Ok(request.respond(response.with_header(header))?)
    }
}
