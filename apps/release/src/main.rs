//! `release`: puts what is in `modules/` in one directory, as a release has it: each rule and pack
//! as its WASM module, each language with the URL and SHA-256 of its pack, and `catalog.json`,
//! made of what each says of itself.

// linter:allow-file confine -- it makes files of files, and knows no repository
use std::{
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context as _, Result, ensure};
use catalog::{Catalog, Entry, Example, Subject};
use clap::Parser;
use lang::Definition;

#[derive(Parser)]
#[command(about)]
struct Arguments {
    /// What it is called: `v0.1.0`.
    version: String,
    /// Where its files will be: a URL, to which a name is added.
    #[arg(long)]
    url: String,
    /// Where the modules were built.
    #[arg(long, default_value = "target/wasm32-wasip2/release")]
    built: PathBuf,
    /// Where to put it all.
    #[arg(long, default_value = "dist")]
    out: PathBuf,
}

/// The directories rules are in, and what those in each are about.
const RULES: [(&str, Subject); 5] = [
    ("modules/rules/arch", Subject::Architecture),
    ("modules/rules/code", Subject::Code),
    ("modules/rules/repo", Subject::Files),
    ("modules/rules/language/rust", Subject::Tool),
    ("modules/rules/language/typescript", Subject::Tool),
];

fn main() -> Result<()> {
    let release = Arguments::parse();
    fs::create_dir_all(&release.out)?;
    let mut entries = Vec::new();
    for (directory, subject) in RULES {
        for path in inside(Path::new(directory))? {
            entries.push(release.rule(&path, subject)?);
        }
    }
    for path in inside(Path::new("modules/languages"))? {
        entries.push(release.language(&path)?);
    }
    entries.sort_by(|a, b| (a.subject, &a.name).cmp(&(b.subject, &b.name)));
    let catalog = Catalog { version: release.version.clone(), entries };
    fs::write(release.out.join(Catalog::FILE), serde_json::to_string_pretty(&catalog)?)?;
    Ok(())
}

impl Arguments {
    fn rule(&self, path: &Path, subject: Subject) -> Result<Entry> {
        let name = name(path)?;
        let wasm =
            fs::read(self.built.join(format!("{name}.wasm"))).with_context(|| name.clone())?;
        let about = host::about(&host::engine()?, &wasm).with_context(|| name.clone())?;
        // Who adds it has this, and nothing else, to write its line by.
        ensure!(about.starts_with(&format!("`{name}`: ")), "`{name}` does not start with its name");
        ensure!(about.contains("```kdl\n"), "`{name}` does not say how a spec says it");
        let example = fs::read_to_string(path.join("example.txt")).with_context(|| name.clone())?;
        let files = bundle::files(&example);
        let text = |called: &str| {
            let text = files.iter().find(|(path, _)| *path == called).map(|(_, text)| text.clone());
            text.with_context(|| format!("the example of `{name}` has no `{called}`"))
        };
        let checks = text("arch.spec")?;
        let names = |line: &&str| !line.starts_with("language ") && !line.starts_with("rule ");
        let example = Example {
            spec: checks.lines().filter(names).collect::<Vec<_>>().join("\n").trim().to_owned(),
            findings: text("findings")?,
        };
        let (url, sha256) = self.put(&format!("{name}.wasm"), &wasm)?;
        Ok(Entry {
            name,
            subject,
            about,
            example: Some(example),
            extensions: Vec::new(),
            url,
            sha256,
        })
    }

    /// The language at `path`, its pack no longer a file beside it.
    fn language(&self, path: &Path) -> Result<Entry> {
        let mut text = fs::read_to_string(path)?;
        let definition = Definition::parse(&text).with_context(|| path.display().to_string())?;
        if let Some(package) = &definition.package {
            let file = package.module.rsplit('/').next().unwrap_or_default();
            let wasm = fs::read(self.built.join(file)).with_context(|| file.to_owned())?;
            let (url, sha256) = self.put(file, &wasm)?;
            let own = format!("module = \"{}\"", package.module);
            ensure!(text.matches(&own).count() == 1, "{} names its pack oddly", path.display());
            text = text.replace(&own, &format!("module = \"{url}\"\nsha256 = \"{sha256}\""));
            Definition::parse(&text)?;
        }
        let name = definition.name.clone();
        let (url, sha256) = self.put(&format!("{name}.toml"), text.as_bytes())?;
        let extensions = definition.grammars.iter().flat_map(|grammar| grammar.extensions.clone());
        Ok(Entry {
            name,
            subject: Subject::Language,
            about: definition.about(),
            example: None,
            extensions: extensions.collect(),
            url,
            sha256,
        })
    }

    /// Writes the file called `name`; its URL and SHA-256.
    fn put(&self, name: &str, bytes: &[u8]) -> Result<(String, String)> {
        fs::write(self.out.join(name), bytes)?;
        Ok((format!("{}/{name}", self.url), fetch::digest(bytes)))
    }
}

/// What is in `directory`, in order.
fn inside(directory: &Path) -> Result<Vec<PathBuf>> {
    let paths = fs::read_dir(directory).with_context(|| directory.display().to_string())?;
    let mut paths = paths.map(|entry| Ok(entry?.path())).collect::<Result<Vec<_>>>()?;
    paths.sort();
    Ok(paths)
}

fn name(path: &Path) -> Result<String> {
    let name = path.file_name().and_then(|name| name.to_str());
    Ok(name.with_context(|| path.display().to_string())?.to_owned())
}
