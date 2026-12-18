//! What Foundry calls files of a project: its `remappings.txt`, or the same in `foundry.toml`.
//! <https://getfoundry.sh/projects/dependencies/#remapping-dependencies>

use anyhow::Result;
use pack::{Alias, Aliasing, Covers, Pack, Spot, Text};
use toml::{Table, Value};

/// Foundry, which knows names of paths and no manifest.
struct Foundry;

impl Pack for Foundry {
    /// What the file called `name`, that is `text`, says. A line is `<start of a path>=<what is there
    /// instead>`.
    fn names(name: &str, text: &Text) -> Result<Aliasing> {
        let settings = name == "foundry.toml";
        let lines: Vec<String> = if settings {
            let settings: Table = text.content().parse()?;
            let own = settings.get("profile").and_then(|all| all.get("default"));
            let own = own.and_then(|own| own.get("remappings")).and_then(Value::as_array);
            own.into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()
        } else {
            text.content().lines().map(str::to_owned).collect()
        };
        let rows = lines.iter().filter_map(|line| line.trim().split_once('='));
        // One after `<directory>:` is for what is in that alone: what it is elsewhere is not certain.
        let (some, all): (Vec<_>, Vec<_>) = rows.partition(|(name, _)| name.contains(':'));
        let parts: Vec<&str> =
            some.iter().filter_map(|(name, _)| Some(name.split_once(':')?.1)).collect();
        let certain =
            |name: &str| !parts.iter().any(|part| part.starts_with(name) || name.starts_with(part));
        let spot = |path: String| Spot { path, asker: false };
        let names = all.into_iter().map(|(name, path)| Alias {
            name: format!("{name}*"),
            paths: if certain(name) { vec![spot(format!("{path}*"))] } else { Vec::new() },
        });
        Ok(Aliasing {
            extends: Vec::new(),
            refers: Vec::new(),
            // Every other path is from where the project is.
            base: settings.then(|| spot(".".to_owned())),
            // Of two that say as much, the compiler takes the last.
            names: Some(names.rev().collect()),
            covers: Covers { files: None, include: None, exclude: None },
        })
    }
}

pack::module!(Foundry);

#[cfg(test)]
mod tests {
    use pack::{Pack as _, Text};

    use super::Foundry;

    fn names(name: &str, text: &str) -> anyhow::Result<Vec<String>> {
        let names = Foundry::names(name, &Text::from(text))?.names.unwrap_or_default();
        let paths =
            |one: &pack::Alias| one.paths.iter().map(|spot| spot.path.clone()).collect::<String>();
        Ok(names.iter().map(|one| format!("{} {}", one.name, paths(one))).collect())
    }

    #[test]
    fn says_what_a_path_starts_with() -> anyhow::Result<()> {
        let lines = "@oz/=contracts/\n\nstd/=a/\nstd/=b/\n";
        assert_eq!(
            names("remappings.txt", lines)?,
            ["std/* b/*", "std/* a/*", "@oz/* contracts/*"]
        );
        let toml = "[profile.default]\nsrc = 'src'\nremappings = ['@oz/=contracts/']\n";
        assert_eq!(names("foundry.toml", toml)?, ["@oz/* contracts/*"]);
        assert_eq!(names("remappings.txt", "lib/a:std/=a/\nstd/=b/")?, ["std/* "]);
        let broken = names("foundry.toml", "[profile").err();
        assert!(broken.is_some_and(|error| error.to_string().contains("line 1")));
        Ok(())
    }
}
