//! What a `.csproj` says: <https://learn.microsoft.com/nuget/consume-packages/package-references-in-project-files>.
//!
//! What it takes from a `Directory.Build.props` or a file it imports is not here.

use anyhow::Result;
use pack::{
    Called, Dependency, Line, Pack, Package, Range, Source, Stated, Text, Version, Visibility,
};
use roxmltree::{Document, Node};

/// .NET, as its projects say.
struct Dotnet;

impl Pack for Dotnet {
    /// What the manifest that is `text` says.
    fn manifest(text: &Text, _: &[Text]) -> Result<Package> {
        let document = Document::parse(text.content())?;
        let root = document.root_element();
        let all = |name: &'static str| {
            let named = move |node: &Node| node.is_element() && node.tag_name().name() == name;
            root.descendants().filter(named)
        };
        let packages = all("PackageReference").filter_map(package);
        let projects = all("ProjectReference").filter_map(project);
        let version = said(root, "Version").and_then(known);
        Ok(Package {
            // Code names namespaces, whatever project they are in.
            called: None,
            version: Version::written(version).map_or(Stated::Unknown, Stated::Said),
            dependencies: packages.chain(projects).collect(),
            visibility: Visibility::Transitive,
            ..Package::named(None)
        })
    }
}

pack::module!(Dotnet);

fn package(one: Node) -> Option<Dependency> {
    let version = said(one, "VersionOverride").or_else(|| said(one, "Version"));
    Some(Dependency {
        called: Called::Unnamed,
        // One that is not here is in a file for all projects.
        requirement: Range::written(version.and_then(known)).map_or(Stated::Unknown, Stated::Said),
        source: Source::Registry,
        ..Dependency::on(one.attribute("Include")?, line(one))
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
        called: Called::Unnamed,
        source: Source::Local(directory.into()),
        ..Dependency::on(name, line(one))
    })
}

/// What `node` says of `name`: as an attribute, or in an element of that name below it.
fn said<'a>(node: Node<'a, 'a>, name: &str) -> Option<&'a str> {
    let below = || node.descendants().find(|one| one.tag_name().name() == name)?.text();
    node.attribute(name).or_else(below).map(str::trim).filter(|text| !text.is_empty())
}

/// `text`, when nothing in it is from elsewhere.
fn known(text: &str) -> Option<&str> {
    (!text.contains("$(")).then_some(text)
}

fn line(node: Node) -> Line {
    Line::from(node.document().text_pos_at(node.range().start).row)
}

#[cfg(test)]
mod tests {
    use pack::{Range, Source, Stated, Text};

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
        let needs = said.dependencies.iter().map(|one| (&*one.package, u32::from(one.line)));
        assert_eq!(
            needs.collect::<Vec<_>>(),
            [("Serilog", 3), ("Moq", 4), ("Far", 5), ("Shop.Db", 6)]
        );
        assert_eq!(said.dependencies[1].requirement, Range::written(Some("4.1")).into());
        assert_eq!(said.dependencies[2].requirement, Stated::Unknown);
        assert_eq!(said.dependencies[3].source, Source::Local("../Shop.Db".into()));
        Ok(())
    }
}
