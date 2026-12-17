//! Puts the catalog of the release in every program that has one. A release names it in `LINTER_CATALOG`; what
//! is built otherwise has none, and says so when it is asked.

// linter:allow-file confine unsaid once -- it speaks to the tool that builds it, by the environment
use std::{
    env, fs,
    io::{self, Write as _},
    path::Path,
};

use serde_json::Value;

fn main() -> io::Result<()> {
    let mut cargo = io::stdout().lock();
    writeln!(cargo, "cargo:rerun-if-env-changed=LINTER_CATALOG")?;
    let mut offered = String::new();
    if let Ok(path) = env::var("LINTER_CATALOG") {
        writeln!(cargo, "cargo:rerun-if-changed={path}")?;
        offered = fs::read_to_string(&path)?;
        let catalog: Value = serde_json::from_str(&offered)?;
        let own = concat!("v", env!("CARGO_PKG_VERSION"));
        if catalog["version"] != own {
            let version = &catalog["version"];
            return Err(io::Error::other(format!("{path} is of {version}, and this is {own}")));
        }
    }
    let out = env::var("OUT_DIR").map_err(io::Error::other)?;
    fs::write(Path::new(&out).join("offered.json"), offered)
}
