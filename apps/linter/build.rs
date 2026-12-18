//! The page is built by `npm run build` in `page`. Without it, this still compiles, and says so
//! when it is asked for the page.

// linter:allow-file confine -- cargo says where to build by the environment, before anything runs
use std::{env, fs, io, path::Path};

fn main() -> io::Result<()> {
    let root = env::var("CARGO_MANIFEST_DIR").map_err(io::Error::other)?;
    fs::create_dir_all(Path::new(&root).join("page/dist"))?;
    let mut out = io::stdout().lock();
    io::Write::write_all(&mut out, b"cargo:rerun-if-changed=page/dist\n")
}
