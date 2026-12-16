//! Says where the languages are that a program knows by itself: those of this repository, or, for a
//! release, where `LINTER_LANGUAGES` says.

// linter:allow-file confine unsaid -- it speaks to the tool that builds it, by the environment
use std::{
    env,
    io::{self, Write as _},
    path::Path,
};

fn main() -> io::Result<()> {
    // It runs where its manifest is.
    let own = Path::new("../../languages").to_owned();
    let given = env::var_os("LINTER_LANGUAGES").map(Into::into);
    let languages = given.unwrap_or(own).canonicalize()?;
    let languages = languages.display();
    let mut cargo = io::stdout().lock();
    writeln!(cargo, "cargo:rerun-if-env-changed=LINTER_LANGUAGES")?;
    writeln!(cargo, "cargo:rerun-if-changed={languages}")?;
    writeln!(cargo, "cargo:rustc-env=LANGUAGES={languages}")
}
