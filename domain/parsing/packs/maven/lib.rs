//! What a `pom.xml` says: <https://maven.apache.org/pom.html>.

mod chain;
mod pom;

// stopslop:allow-file once -- each manager has words of its own, and some are the same
use anyhow::Result;
use chain::Chain;
use pack::{Fit, Manifest, Members, Parent, Pattern, Place, Text, Version, Workspace};
use pom::Element;
use roxmltree::{Document, Node};

/// Read the project with its supplied parent POMs, nearest first.
fn manifest(text: &Text, above: &[Text]) -> Result<Manifest> {
    let texts = std::iter::once(text).chain(above).map(Text::content);
    let documents: Vec<Document> = texts.map(Document::parse).collect::<Result<_, _>>()?;
    let chain = Chain::of(&documents);
    let project = documents[0].root_element();
    // Profiles can be active outside this checkout. Report their declarations after the base project.
    let parts = || std::iter::once(project).chain(project.profiles());
    let needed = parts().flat_map(Element::needed);
    let modules = parts().flat_map(|part| {
        // Accept both section names, retaining each section's order.
        part.listed("modules", "module").chain(part.listed("subprojects", "subproject"))
    });
    let modules = modules.filter_map(|module| Some(Pattern::Include(module.said()?.to_owned())));
    let name = chain.own("groupId").zip(chain.own("artifactId"));
    let version = Version::written(chain.own("version").as_deref());
    Ok(Manifest {
        // Code names packages of classes, whatever their artifact is called.
        called: None,
        version: version.unwrap_or(Version::Unknown),
        inherits: project.child("parent").map(parent),
        workspace: Some(Workspace::of(Members::of(modules))),
        dependencies: chain.dependencies(text, needed),
        ..Manifest::named(name.map(|(group, name)| format!("{group}:{name}")))
    })
}

/// A module is taken from here when it is of that very version: a range may be any.
fn fits(version: Option<&str>, requirement: &str) -> Fit {
    if requirement.contains(['[', '(', ',']) {
        Fit::Unknown
    } else {
        (version == Some(requirement)).into()
    }
}

pack::guest!(manifest, fits);

/// The default parent path is `..`. An empty `relativePath` disables the local lookup.
fn parent(parent: Node) -> Parent {
    let path = match parent.child("relativePath") {
        Some(path) => path.text().unwrap_or_default().trim(),
        None => "..",
    };
    let whole = |text: &&str| !text.contains("${");
    match parent.text_of("groupId").zip(parent.text_of("artifactId")) {
        Some((group, name)) if !path.is_empty() => Parent::At(Place {
            path: path.into(),
            name: Some(format!("{group}:{name}")),
            version: parent.text_of("version").filter(whole).map(str::to_owned),
        }),
        _ => Parent::Elsewhere,
    }
}

#[cfg(test)]
mod tests {
    use anyhow::Result;
    use pack::{Parent, Place, Purpose, Requirement, Text};

    use super::manifest;

    const TEXT: &str = r#"<project xmlns="http://maven.apache.org/POM/4.0.0">
  <parent><groupId>org.shop</groupId><artifactId>all</artifactId><version>2</version></parent>
  <artifactId>api</artifactId>
  <properties><a.b>1.${c}</a.b><c>5</c><loop>${loop}</loop></properties>
  <dependencies>
    <dependency><groupId>${project.groupId}</groupId><artifactId>db</artifactId><version>${project.version}</version></dependency>
    <!-- <dependency><groupId>no</groupId><artifactId>no</artifactId></dependency> -->
    <dependency><groupId>x</groupId><artifactId>one</artifactId><version>${a.b}</version></dependency>
    <dependency><groupId>x</groupId><artifactId>two</artifactId><version>${above}</version></dependency>
    <dependency><groupId>x</groupId><artifactId>three</artifactId><version>${loop}</version><scope>test</scope></dependency>
    <dependency><groupId>x</groupId><artifactId>four</artifactId></dependency>
    <dependency><groupId>x</groupId><artifactId>four</artifactId><classifier>tests</classifier></dependency>
  </dependencies>
</project>"#;

    const ABOVE: &str = "<project><groupId>org.shop</groupId><artifactId>all</artifactId>
        <version>2</version><properties><above>7</above><c>0</c></properties>
        <dependencyManagement><dependencies><dependency><groupId>x</groupId>
        <artifactId>four</artifactId><version>4.${c}</version><scope>test</scope></dependency>
        </dependencies></dependencyManagement></project>";

    #[test]
    fn fills_in_what_it_says_itself() -> Result<()> {
        let said = manifest(&Text::from(TEXT), &[])?;
        assert_eq!(said.name.as_deref(), Some("org.shop:api"));
        let parent = Parent::At(Place {
            path: "..".into(),
            name: Some("org.shop:all".to_owned()),
            version: Some("2".to_owned()),
        });
        assert_eq!(said.inherits, Some(parent));
        let of = said.dependencies.iter();
        let of = of.map(|one| (&*one.package, one.requirement.clone(), one.line));
        assert_eq!(
            of.take(4).collect::<Vec<_>>(),
            [
                ("org.shop:db", Requirement::Said("2".to_owned()), 6),
                ("x:one", Requirement::Said("1.5".to_owned()), 8),
                ("x:two", Requirement::Unknown, 9),
                ("x:three", Requirement::Unknown, 10),
            ]
        );
        assert_eq!(said.dependencies[3].purpose, Some(Purpose::Development));
        Ok(())
    }

    #[test]
    fn inherits_first_and_fills_in_then() -> Result<()> {
        let said = manifest(&Text::from(TEXT), &[Text::from(ABOVE)])?;
        let versions = said.dependencies.iter().map(|one| one.requirement.clone());
        let versions: Vec<_> = versions.collect();
        // `c` is its own in what is managed above, too; with another classifier it is not managed.
        assert_eq!(
            versions[2..],
            [
                Requirement::Said("7".to_owned()),
                Requirement::Unknown,
                Requirement::Said("4.5".to_owned()),
                Requirement::Unknown
            ]
        );
        assert_eq!(said.dependencies[4].purpose, Some(Purpose::Development));
        Ok(())
    }

    #[test]
    fn later_lookups_respect_the_same_parent_boundary() -> Result<()> {
        // Several misses precede x:four. None may search past this parent.
        let profile = "<project><profiles><profile><dependencyManagement/>
            </profile></profiles></project>";
        let import = "<project><dependencyManagement><dependencies>
            <dependency><groupId>x</groupId><artifactId>other</artifactId><scope>import</scope></dependency>
            </dependencies></dependencyManagement></project>";
        for parent in [profile, import] {
            let ancestors = [Text::from(parent), Text::from(ABOVE)];
            let project = manifest(&Text::from(TEXT), &ancestors)?;
            let fourth = &project.dependencies[4];
            assert_eq!(fourth.package, "x:four");
            assert_eq!(fourth.requirement, Requirement::Unknown);
            assert_eq!(fourth.purpose, Some(Purpose::Use));
        }
        Ok(())
    }
}
