//! What Foundry calls files of a project: its `remappings.txt`, or the same in `foundry.toml`.
//! <https://getfoundry.sh/projects/dependencies/#remapping-dependencies>

use anyhow::Result;
use pack::{
    Pack, Text,
    contract::aliases::{Alias, Location, Settings},
    toml::{Item, Root},
};

/// Foundry, which knows names of paths and no manifest.
struct Foundry;

impl Pack for Foundry {
    /// What the file called `name`, that is `text`, says. A line is `<start of a path>=<what is there
    /// instead>`.
    fn alias_file(name: &str, text: &Text) -> Result<Settings> {
        let toml = name == "foundry.toml";
        let lines: Vec<String> = if toml {
            let root = Root::read(text)?;
            let own = root.item().at(&["profile", "default", "remappings"]);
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
        Ok(Settings {
            // Every other path is from where the project is.
            base: toml.then(|| Location::Writer(".".to_owned())),
            // Of two that say as much, the compiler takes the last.
            aliases: Some(aliases.rev().collect()),
            ..Settings::default()
        })
    }
}

pack::guest!(Foundry);

#[cfg(test)]
mod tests {
    use pack::{
        Pack as _, Text,
        contract::aliases::{Alias, Location},
    };

    use super::Foundry;

    fn aliased(name: &str, text: &str) -> anyhow::Result<Vec<String>> {
        let aliases = Foundry::alias_file(name, &Text::from(text))?.aliases.unwrap_or_default();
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
            aliased("remappings.txt", lines)?,
            ["std/* b/*", "std/* a/*", "@oz/* contracts/*"]
        );
        let toml = "[profile.default]\nsrc = 'src'\nremappings = ['@oz/=contracts/']\n";
        assert_eq!(aliased("foundry.toml", toml)?, ["@oz/* contracts/*"]);
        assert_eq!(aliased("remappings.txt", "lib/a:std/=a/\nstd/=b/")?, ["std/* "]);
        let broken = aliased("foundry.toml", "[profile").err();
        assert!(broken.is_some_and(|error| error.to_string().contains("line 1")));
        Ok(())
    }
}
