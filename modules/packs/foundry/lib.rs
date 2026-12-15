//! What Foundry calls files of a project: its `remappings.txt`, or the same in `foundry.toml`.
//! <https://getfoundry.sh/projects/dependencies/#remapping-dependencies>

use anyhow::{Result, bail};
use pack::{Alias, Aliasing, Manifest};
use toml::{Table, Value};

/// Foundry has no packages: what others wrote is a directory here.
fn read(_: &str, _: &[String]) -> Result<Manifest> {
    bail!("Foundry has no manifest of a package")
}

/// What the file that is `text` says. A line is `<start of a path>=<what is there instead>`.
fn aliases(text: &str) -> Result<Aliasing> {
    // No line of a `remappings.txt` is TOML: a path is not, without quotes.
    let settings = text.parse::<Table>().ok().filter(|settings| !settings.is_empty());
    let lines: Vec<String> = match &settings {
        Some(settings) => {
            let own = settings.get("profile").and_then(|all| all.get("default"));
            let own = own.and_then(|own| own.get("remappings")).and_then(Value::as_array);
            own.into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()
        }
        None => text.lines().map(str::to_owned).collect(),
    };
    let rows = lines.iter().filter_map(|line| line.trim().split_once('='));
    // One after `<directory>:` is for what is in that alone: what it is elsewhere is not certain.
    let (some, all): (Vec<_>, Vec<_>) = rows.partition(|(name, _)| name.contains(':'));
    let parts = some.iter().filter_map(|(name, _)| Some(name.split_once(':')?.1));
    let parts: Vec<&str> = parts.collect();
    let certain =
        |name: &str| !parts.iter().any(|part| part.starts_with(name) || name.starts_with(part));
    let names = all
        .into_iter()
        .filter(|(name, _)| certain(name))
        .map(|(name, path)| Alias { name: format!("{name}*"), paths: vec![format!("{path}*")] });
    Ok(Aliasing {
        extends: Vec::new(),
        refers: Vec::new(),
        // Every other path is from where the project is.
        base: Some(".".to_owned()),
        names: Some(names.collect()),
    })
}

pack::packager!(read, aliases = aliases);

#[cfg(test)]
mod tests {
    use std::slice::from_ref;

    use super::aliases;

    fn names(text: &str) -> anyhow::Result<Vec<(String, String)>> {
        let names = aliases(text)?.names.unwrap_or_default();
        Ok(names.into_iter().map(|one| (one.name, one.paths.concat())).collect())
    }

    #[test]
    fn says_what_a_path_starts_with() -> anyhow::Result<()> {
        let own = ("@oz/contracts/*".to_owned(), "contracts/*".to_owned());
        assert_eq!(names("@oz/contracts/=contracts/\n\n")?, from_ref(&own));
        let toml = "[profile.default]\nsrc = 'src'\nremappings = ['@oz/contracts/=contracts/']\n";
        assert_eq!(names(toml)?, from_ref(&own));
        assert_eq!(names("@oz/contracts/=contracts/\nlib/a:std/=a/\nstd/=b/")?, [own]);
        assert_eq!(names("[profile.default]\nsrc = 'src'\n")?, []);
        Ok(())
    }
}
