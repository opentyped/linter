//! What a `.csproj` says: <https://learn.microsoft.com/nuget/consume-packages/package-references-in-project-files>.
//!
//! What it takes from a `Directory.Build.props` or a file it imports is not here.

use anyhow::Result;
use pack::{Dependency, Manifest, Name, Requirement, Source, Text, Version, Visibility};
use roxmltree::{Document, Node};

/// What the manifest that is `text` says.
fn manifest(text: &Text, _: &[Text]) -> Result<Manifest> {
    let document = Document::parse(text.content())?;
    let root = document.root_element();
    let all = |name: &'static str| {
        let named = move |node: &Node| node.is_element() && node.tag_name().name() == name;
        root.descendants().filter(named)
    };
    let packages = all("PackageReference").filter_map(|node| package(text, node));
    let projects = all("ProjectReference").filter_map(|node| project(text, node));
    let version = said(root, "Version").and_then(known);
    Ok(Manifest {
        version: Version::written(version).unwrap_or(Version::Unknown),
        dependencies: packages.chain(projects).collect(),
        visibility: Visibility::Transitive,
        // Code names namespaces, whatever project they are in.
        ..Manifest::named(None)
    })
}

pack::guest!(manifest);

fn package(text: &Text, one: Node) -> Option<Dependency> {
    let version = said(one, "VersionOverride").or_else(|| said(one, "Version"));
    Some(Dependency {
        called: Name::Namespaced,
        // One that is not here is in a file for all projects.
        requirement: Requirement::written(version.and_then(known)).unwrap_or(Requirement::Unknown),
        ..Dependency::on(one.attribute("Include")?, text.line_of(one.range().start))
    })
}

/// Another project: the directory it is in.
fn project(text: &Text, one: Node) -> Option<Dependency> {
    let path = known(one.attribute("Include")?)?.replace('\\', "/");
    let (directory, file) = path.rsplit_once('/').unwrap_or((".", &path));
    let name = file.rsplit_once('.').map_or(file, |(name, _)| name);
    Some(Dependency {
        called: Name::Namespaced,
        source: Source::Local(directory.into()),
        ..Dependency::on(name, text.line_of(one.range().start))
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

#[cfg(test)]
mod tests {
    use pack::{Requirement, Source, Text};

    use super::manifest;

    #[test]
    fn says_what_a_project_needs() -> anyhow::Result<()> {
        let said = manifest(
            &Text::from(
                r#"<Project Sdk="Microsoft.NET.Sdk">
  <ItemGroup>
    <PackageReference Include="Serilog" Version="4.0.0" />
    <ProjectReference Include="..\Shop.Db\Shop.Db.csproj" />
    <PackageReference Include="Moq"><Version>4.1</Version></PackageReference>
    <PackageReference Include="Far" />
  </ItemGroup>
</Project>"#,
            ),
            &[],
        )?;
        let needs = said.dependencies.iter().map(|one| (&*one.package, one.line));
        assert_eq!(
            needs.collect::<Vec<_>>(),
            [("Serilog", 3), ("Moq", 5), ("Far", 6), ("Shop.Db", 4)]
        );
        assert_eq!(said.dependencies[1].requirement, Requirement::Said("4.1".to_owned()));
        assert_eq!(said.dependencies[2].requirement, Requirement::Unknown);
        assert_eq!(said.dependencies[3].source, Source::Local("../Shop.Db".to_owned()));
        Ok(())
    }
}
