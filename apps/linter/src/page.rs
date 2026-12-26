//! A page on this machine that shows a codebase: its files, how they depend and cluster, and what is
//! wrong with them. Each load looks at the code anew. The map of the repository it reads once a load is
//! here too, and `ui/src/api/map.ts` is written from its types.

mod api;

use std::{collections::HashMap, io::stdout, net::Ipv4Addr, path::Path};

use anyhow::{Context as _, Result, anyhow};
use arch::{Arch, Linter};
use download::Cache;
use graph::{FileId, Tie, Ties};
use host::{Repository, Trust};
use include_dir::{Dir, include_dir};
use itertools::Itertools as _;
use serde::Serialize;
use spec::{Layers, Name, layer::Instance};
use tiny_http::{Header, Method, Request, Response, Server};
use ts_rs::TS;

/// The page, as `npm run build` in `ui` made it.
static PAGE: Dir = include_dir!("$CARGO_MANIFEST_DIR/ui/dist");

/// Bind to loopback and print the assigned port, including when the caller requested port zero.
pub(crate) fn serve(directory: &Path, cache: &Cache, port: u16) -> Result<()> {
    let root = workflow::root(directory)?;
    let api = api::Api::new(&root, cache);
    let server = Server::http((Ipv4Addr::LOCALHOST, port))
        .map_err(|error| anyhow!("port {port}: {error}"))?;
    let port = server.server_addr().to_ip().context("it has no IP address")?.port();
    io::line(&mut stdout(), &format!("http://localhost:{port}"))?;
    for mut request in server.incoming_requests() {
        let answer = route(&api, &mut request, port);
        drop(answer.send(request));
    }
    Ok(())
}

fn route(api: &api::Api<'_>, request: &mut Request, port: u16) -> Answer {
    match request.url() {
        _ if !is_own(request, port) => Answer::text(403, "this page is for this machine"),
        path if path.starts_with("/api/") => match api.answer(request) {
            Ok(value) => Answer::json(Ok(value)),
            Err(error) => Answer::text(400, &format!("{error:#}")),
        },
        path => page(api, path),
    }
}

fn page(api: &api::Api<'_>, path: &str) -> Answer {
    let open = || Arch::open(api.directory, api.cache);
    match path {
        "/map.json" => Answer::json(open().and_then(|arch| Map::of(&arch))),
        "/problems.json" => {
            Answer::json(open().and_then(|arch| Linter::locked(&arch)?.check(Trust::Nothing)))
        }
        path => Answer::page(path),
    }
}

fn header<'a>(request: &'a Request, name: &'static str) -> Option<&'a str> {
    request.headers().iter().find(|h| h.field.equiv(name)).map(|h| h.value.as_str())
}

fn is_own(request: &Request, port: u16) -> bool {
    let Some(host) = header(request, "Host") else { return false };
    let own = [format!("localhost:{port}"), format!("127.0.0.1:{port}")];
    own.iter().any(|name| name == host)
        && header(request, "Origin").is_none_or(|value| value == format!("http://{host}"))
        && (*request.method() == Method::Get || json_write(request))
}

fn json_write(request: &Request) -> bool {
    request.url().starts_with("/api/")
        && matches!(request.method(), Method::Post | Method::Delete)
        && header(request, "Content-Type")
            .is_some_and(|h| h.split(';').next() == Some("application/json"))
}

struct Answer {
    kind: String,
    status: u16,
    body: Vec<u8>,
}

impl Answer {
    fn text(status: u16, text: &str) -> Self {
        let kind = "text/plain; charset=utf-8".to_owned();
        Self { kind, status, body: text.as_bytes().to_vec() }
    }

    fn json(value: Result<impl Serialize>) -> Self {
        match value.and_then(|value| Ok(serde_json::to_vec(&value)?)) {
            Ok(body) => Self { kind: "application/json".to_owned(), status: 200, body },
            Err(error) => Self::text(500, &format!("{error:#}")),
        }
    }

    /// The part of the page at `url`.
    fn page(url: &str) -> Self {
        let path = url.trim_start_matches('/');
        let path = if path.is_empty() { "index.html" } else { path };
        match PAGE.get_file(path) {
            Some(file) => Self { kind: kind(path), status: 200, body: file.contents().to_vec() },
            None if path == "index.html" => {
                Self::text(500, "the page is not built: run `npm run build` in apps/linter/ui")
            }
            None => Self::text(404, "not here"),
        }
    }

    fn send(self, request: Request) -> Result<()> {
        let header = Header::from_bytes("Content-Type", self.kind.as_bytes());
        let header = header.map_err(|()| anyhow!("{} is no header", self.kind))?;
        let response = Response::from_data(self.body).with_status_code(self.status);
        let mut response = response.with_header(header);
        for (name, value) in [
            ("Cache-Control", "no-store"),
            ("X-Frame-Options", "DENY"),
            ("X-Content-Type-Options", "nosniff"),
        ] {
            response.add_header(
                Header::from_bytes(name, value).map_err(|()| anyhow!("invalid header"))?,
            );
        }
        Ok(request.respond(response)?)
    }
}

/// The map of a repository: its files, where they belong and what they use.
#[derive(Serialize, TS)]
pub(crate) struct Map {
    name: String,
    /// As the spec has them, the most generic first.
    layers: Vec<String>,
    files: Vec<File>,
    /// Which file names which, by their numbers in `files`; how often; and whether it is that very
    /// file, and not only something in its package. Without field names, for there are many.
    ties: Vec<(usize, usize, u32, bool)>,
}

/// A file with code.
#[derive(Serialize, TS)]
struct File {
    path: String,
    lines: u32,
    test: bool,
    /// Each layer it is in, outermost first.
    places: Vec<Place>,
    cluster: Option<usize>,
}

/// A layer a file is in, and the instance of it the file is in.
#[derive(Serialize, TS)]
struct Place {
    /// The layer, as the map's `layers` name it.
    layer: String,
    /// The instance, from the root: a directory, or the file itself.
    instance: String,
}

impl Map {
    /// The map of the repository of `arch`.
    pub(crate) fn of(arch: &Arch) -> Result<Self> {
        let repository = Linter::locked(arch)?.repository()?;
        let places = repository.places();
        let Repository { root, spec, graph, .. } = repository;
        let ties = Ties::of(&graph);
        let clusters = ties.clusters(&graph)?;
        let mut cluster_of = HashMap::new();
        for (at, cluster) in clusters.iter().enumerate() {
            cluster_of.extend(cluster.iter().map(|path| (*path, at)));
        }
        // The page counts files from 0: only those with code.
        let code = |at: &FileId| {
            let file = &graph.files[at.index()];
            file.language.is_some() && !file.declarations.is_empty()
        };
        let all = (0..graph.files.len() as u32).map(FileId::from);
        let shown: Vec<FileId> = all.filter(code).collect();
        let number: HashMap<FileId, usize> =
            shown.iter().enumerate().map(|(at, file)| (*file, at)).collect();
        let place = |instance: &Instance| Place {
            layer: title(instance.around.names().iter().chain([&instance.layer])),
            instance: instance.path.to_string(),
        };
        let file = |at: &FileId| {
            let file = &graph.files[at.index()];
            File {
                path: file.path.clone(),
                lines: graph.declarations_of(file)[0].syntax.size(),
                test: file.test,
                places: places.get(&file.path).into_iter().flatten().map(place).collect(),
                cluster: cluster_of.get(file.path.as_str()).copied(),
            }
        };
        let tie = |tie: &Tie| {
            let (from, to) = (*number.get(&tie.from)?, *number.get(&tie.to)?);
            Some((from, to, tie.count, tie.sure))
        };
        let name = root.file_name().map(|name| name.to_string_lossy().into_owned());
        Ok(Self {
            name: name.unwrap_or_default(),
            layers: names(spec.layers()),
            files: shown.iter().map(file).collect(),
            ties: ties.iter().filter_map(tie).collect(),
        })
    }
}

/// The names of `layers` and those inside them, as the spec has them, each with those around it.
fn names(layers: Layers) -> Vec<String> {
    layers.all().into_iter().map(|(chain, _)| title(chain.names())).collect()
}

/// The name the page has for a layer: its own, after those of the layers around it.
fn title<'a>(chain: impl IntoIterator<Item = &'a Name>) -> String {
    chain.into_iter().map(Name::as_str).join(" / ")
}

/// The media type of the file at `path`, as its extension says: of text, in UTF-8, as the page is written.
fn kind(path: &str) -> String {
    let kind = mime_guess::from_path(path).first_or_octet_stream();
    if kind.type_() == mime_guess::mime::TEXT {
        format!("{kind}; charset=utf-8")
    } else {
        kind.to_string()
    }
}

#[cfg(test)]
mod tests {
    use std::{fs, path::Path};

    use host::{Finding, Report};
    use ts_rs::{Config, TS as _};

    use super::{File, Map, Place, kind};

    /// Writes `types` to the page's `api/{name}.ts`, and says whether they were so already.
    fn written(name: &str, types: &[String]) -> anyhow::Result<bool> {
        let types: Vec<String> = types.iter().map(|one| format!("\nexport {one}\n")).collect();
        let text = format!(
            "// Written by the tests of `linter`, from its Rust types.\n{}",
            types.concat()
        );
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("ui/src/api/{name}.ts"));
        let before = fs::read_to_string(&path).unwrap_or_default();
        fs::write(&path, &text)?;
        Ok(before == text)
    }

    #[test]
    fn the_page_knows_what_it_reads() -> anyhow::Result<()> {
        let config = Config::new().with_large_int("number");
        let map = written("map", &[Place::decl(&config), File::decl(&config), Map::decl(&config)])?;
        let report = written("report", &[Finding::decl(&config), Report::decl(&config)])?;
        assert!(map && report, "they were old, and are written anew: build the page again");
        Ok(())
    }

    #[test]
    fn each_file_is_sent_as_what_it_is() {
        assert_eq!(kind("index.html"), "text/html; charset=utf-8");
        assert_eq!(kind("assets/index.js"), "text/javascript; charset=utf-8");
        assert_eq!(kind("assets/icon.svg"), "image/svg+xml");
        assert_eq!(kind("assets/font.woff2"), "font/woff2");
        assert_eq!(kind("assets/unknown.zzz"), "application/octet-stream");
    }
}
