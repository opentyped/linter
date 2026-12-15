//! Puts the catalog of the release in the program. A release names it in `LINTER_CATALOG`; what
//! is built otherwise has none, and says so when it is asked.

// linter:allow-file confine unsaid -- it speaks to the tool that builds it, by the environment
use std::{env, fs, io, path::Path};

fn main() -> io::Result<()> {
    let out = env::var("OUT_DIR").map_err(io::Error::other)?;
    let catalog = env::var("LINTER_CATALOG").ok().map(fs::read_to_string).transpose()?;
    fs::write(Path::new(&out).join("offered.json"), catalog.unwrap_or_default())?;
    let mut out = io::stdout().lock();
    io::Write::write_all(&mut out, b"cargo:rerun-if-env-changed=LINTER_CATALOG\n")
}
