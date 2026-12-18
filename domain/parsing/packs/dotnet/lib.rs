//! What a `.csproj` says: <https://learn.microsoft.com/nuget/consume-packages/package-references-in-project-files>.
//!
//! What it takes from a `Directory.Build.props` or a file it imports is not here.

use anyhow::Result;
use pack::{Dependency, Manifest, Pack, Reach, Source, Text, Version};
use roxmltree::{Document, Node};

/// .NET, as its projects say.
struct Dotnet;

impl Pack for Dotnet {
    /// What the manifest that is `text` says.
    fn manifest(text: &Text, _: &[Text]) -> Result<Manifest> {
        let document = Document::parse(text.content())?;
        let root = document.root_element();
        let all = |name: &'static str| {
            let named = move |node: &Node| node.is_element() && node.tag_name().name() == name;
            root.descendants().filter(named)
        };
        let packages = all("PackageReference").filter_map(package);
        let projects = all("ProjectReference").filter_map(project);
        Ok(Manifest {
            // Code names namespaces, whatever project they are in.
            called: None,
            version: said(root, "Version").map_or(Version::Unknown, written),
            dependencies: packages.chain(projects).collect(),
            reach: Reach::Through,
            ..Manifest::new(None)
        })
    }
}

pack::module!(Dotnet);

fn package(one: Node) -> Option<Dependency> {
    let version = said(one, "VersionOverride").or_else(|| said(one, "Version"));
    Some(Dependency {
        called: None,
        // One that is not here is in a file for all projects.
        version: version.map_or(Version::Unknown, written),
        source: Source::Registry,
        ..Dependency::new(one.attribute("Include")?, line(one))
    })
}

/// Another project: the directory it is in.
fn project(one: Node) -> Option<Dependency> {
    let path = one.attribute("Include")?.replace('\\', "/");
    if path.contains("$(") {
        return None;
    }
    let (directory, file) = path.rsplit_once('/').unwrap_or((".", &path));
    let name = file.rsplit_once('.').map_or(file, |(name, _)| name);
    Some(Dependency {
        called: None,
        source: Source::Directory(directory.to_owned()),
        ..Dependency::new(name, line(one))
    })
}

/// What `node` says of `name`: as an attribute, or in an element of that name below it.
fn said<'a>(node: Node<'a, 'a>, name: &str) -> Option<&'a str> {
    let below = || node.descendants().find(|one| one.tag_name().name() == name)?.text();
    node.attribute(name).or_else(below).map(str::trim).filter(|text| !text.is_empty())
}

/// `text`, when nothing in it is from elsewhere.
fn written(text: &str) -> Version {
    if text.contains("$(") { Version::Unknown } else { Version::Is(text.to_owned()) }
}

fn line(node: Node) -> u32 {
    node.document().text_pos_at(node.range().start).row
}

#[cfg(test)]
mod tests {
    use pack::{Source, Text, Version};

    use pack::Pack as _;

    use super::Dotnet;

    #[test]
    fn says_what_a_project_needs() -> anyhow::Result<()> {
        let said = Dotnet::manifest(
            &Text::from(
                r#"<Project Sdk="Microsoft.NET.Sdk">
  <ItemGroup>
    <PackageReference Include="Serilog" Version="4.0.0" />
    <PackageReference Include="Moq"><Version>4.1</Version></PackageReference>
    <PackageReference Include="Far" />
    <ProjectReference Include="..\Shop.Db\Shop.Db.csproj" />
  </ItemGroup>
</Project>"#,
            ),
            &[],
        )?;
        let needs = said.dependencies.iter().map(|one| (&*one.package, one.line));
        assert_eq!(
            needs.collect::<Vec<_>>(),
            [("Serilog", 3), ("Moq", 4), ("Far", 5), ("Shop.Db", 6)]
        );
        assert_eq!(said.dependencies[1].version, Version::Is("4.1".to_owned()));
        assert_eq!(said.dependencies[2].version, Version::Unknown);
        assert_eq!(said.dependencies[3].source, Source::Directory("../Shop.Db".to_owned()));
        Ok(())
    }
}
