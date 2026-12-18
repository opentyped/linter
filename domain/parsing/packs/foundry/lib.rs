//! What Foundry calls files of a project: its `remappings.txt`, or the same in `foundry.toml`.
//! <https://getfoundry.sh/projects/dependencies/#remapping-dependencies>

use anyhow::Result;
use pack::{
    Pack, Text,
    mapping::{Alias, Location, Mapping},
    toml::{Item, Root},
};

/// Foundry, which knows names of paths and no manifest.
struct Foundry;

impl Pack for Foundry {
    /// What the file called `name`, that is `text`, says. A line is `<start of a path>=<what is there
    /// instead>`.
    fn mapping(name: &str, text: &Text) -> Result<Mapping> {
        let settings = name == "foundry.toml";
        let lines: Vec<String> = if settings {
            let settings = Root::read(text)?;
            let own = settings.item().at(&["profile", "default", "remappings"]);
            own.into_iter().flat_map(Item::texts).map(str::to_owned).collect()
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
        let aliases = all.into_iter().map(|(name, path)| Alias {
            name: format!("{name}*"),
            targets: if certain(name) {
                vec![Location::Writer(format!("{path}*"))]
            } else {
                Vec::new()
            },
        });
        Ok(Mapping {
            // Every other path is from where the project is.
            base: settings.then(|| Location::Writer(".".to_owned())),
            // Of two that say as much, the compiler takes the last.
            aliases: Some(aliases.rev().collect()),
            ..Mapping::default()
        })
    }
}

pack::guest!(Foundry);

#[cfg(test)]
mod tests {
    use pack::{
        Pack as _, Text,
        mapping::{Alias, Location},
    };

    use super::Foundry;

    fn mapped(name: &str, text: &str) -> anyhow::Result<Vec<String>> {
        let aliases = Foundry::mapping(name, &Text::from(text))?.aliases.unwrap_or_default();
        let path = |target: &Location| match target {
            Location::Writer(path) | Location::Asker(path) => path.clone(),
        };
        let paths = |one: &Alias| one.targets.iter().map(path).collect::<String>();
        Ok(aliases.iter().map(|one| format!("{} {}", one.name, paths(one))).collect())
    }

    #[test]
    fn says_what_a_path_starts_with() -> anyhow::Result<()> {
        let lines = "@oz/=contracts/\n\nstd/=a/\nstd/=b/\n";
        assert_eq!(
            mapped("remappings.txt", lines)?,
            ["std/* b/*", "std/* a/*", "@oz/* contracts/*"]
        );
        let toml = "[profile.default]\nsrc = 'src'\nremappings = ['@oz/=contracts/']\n";
        assert_eq!(mapped("foundry.toml", toml)?, ["@oz/* contracts/*"]);
        assert_eq!(mapped("remappings.txt", "lib/a:std/=a/\nstd/=b/")?, ["std/* "]);
        let broken = mapped("foundry.toml", "[profile").err();
        assert!(broken.is_some_and(|error| error.to_string().contains("line 1")));
        Ok(())
    }
}
