//! What a `pom.xml` says: <https://maven.apache.org/pom.html>.

mod chain;
mod tag;

// linter:allow-file once -- each manager has words of its own, and some are the same
use anyhow::Result;
use chain::{Chain, Managed};
use pack::{
    Dependency, Fit, Manifest, Pack, Parent, Place, Purpose, Source, Text, Version, Workspace,
};
use roxmltree::{Document, Node};
use tag::Tag;

/// Maven, as its projects say.
struct Maven;

impl Pack for Maven {
    /// What the manifest that is `text`, and inherits from those `above`, says.
    fn manifest(text: &Text, above: &[Text]) -> Result<Manifest> {
        let texts = std::iter::once(text).chain(above).map(Text::content);
        let documents: Vec<Document> = texts.map(Document::parse).collect::<Result<_, _>>()?;
        let chain = Chain::of(&documents);
        let project = documents[0].root_element();
        // What a profile adds is there when it is on: who reads this cannot know that it is not.
        let parts: Vec<Node> = std::iter::once(project).chain(project.profiles()).collect();
        let needed = parts.iter().flat_map(Tag::needed);
        let modules = parts.iter().flat_map(|part| {
            // Maven 4 calls them so.
            [part.listed("modules", "module"), part.listed("subprojects", "subproject")].concat()
        });
        let modules = modules.filter_map(|module| module.said().map(str::to_owned));
        let name = chain.own("groupId").zip(chain.own("artifactId"));
        Ok(Manifest {
            // Code names packages of classes, whatever their artifact is called.
            called: None,
            version: chain.own("version").map_or(Version::Unknown, Version::Is),
            parent: project.child("parent").map_or(Parent::None, parent),
            workspace: Some(Workspace::new(modules)),
            dependencies: needed.map(|one| dependency(&chain, one)).collect(),
            ..Manifest::new(name.map(|(group, name)| format!("{group}:{name}")))
        })
    }

    /// A module is taken from here when it is of that very version: a range may be any.
    fn fits(version: Option<&str>, range: &str) -> Fit {
        if range.contains(['[', '(', ',']) { Fit::Unknown } else { (version == Some(range)).into() }
    }
}

pack::module!(Maven);

/// The one in the directory above when nothing is said, and only if it is the one named.
fn parent(parent: Node) -> Parent {
    let path = match parent.child("relativePath") {
        Some(path) => path.text().unwrap_or_default().trim(),
        None => "..",
    };
    let whole = |text: &&str| !text.contains("${");
    match parent.text_of("groupId").zip(parent.text_of("artifactId")) {
        Some((group, name)) if !path.is_empty() => Parent::At(Place {
            path: path.to_owned(),
            name: Some(format!("{group}:{name}")),
            version: parent.text_of("version").filter(whole).map(str::to_owned),
        }),
        _ => Parent::Elsewhere,
    }
}

fn dependency(chain: &Chain, one: Node) -> Dependency {
    // As written, when part of it is not here: it is needed all the same.
    let part = |name| chain.told(one.text_of(name).unwrap_or_default());
    let managed = chain.managed(one);
    let version = match (one.text_of("version"), &managed) {
        (Some(version), _) => chain.filled(version).map_or(Version::Unknown, Version::Is),
        (None, Managed::As { version, .. }) => {
            version.clone().map_or(Version::Unknown, Version::Is)
        }
        (None, Managed::Unknown | Managed::Nowhere) => Version::Unknown,
    };
    let scope = one.text_of("scope").map(str::to_owned);
    let scope = scope.or(if let Managed::As { scope, .. } = managed { scope } else { None });
    let line = one.document().text_pos_at(one.range().start).row;
    Dependency {
        called: None,
        version,
        source: match scope.as_deref() {
            Some("system") => Source::Address(part("systemPath")),
            _ => Source::Together,
        },
        ..Dependency::new(&format!("{}:{}", part("groupId"), part("artifactId")), line)
    }
    .of(match scope.as_deref() {
        Some("test") => Purpose::Development,
        _ => Purpose::Use,
    })
}

#[cfg(test)]
mod tests {
    use anyhow::Result;
    use pack::{Parent, Place, Purpose, Text, Version};

    use pack::Pack as _;

    use super::Maven;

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

    fn is(text: &str) -> Version {
        Version::Is(text.to_owned())
    }

    #[test]
    fn fills_in_what_it_says_itself() -> Result<()> {
        let said = Maven::manifest(&Text::from(TEXT), &[])?;
        assert_eq!(said.name.as_deref(), Some("org.shop:api"));
        let Parent::At(Place { path, name, version }) = &said.parent else {
            return Err(anyhow::anyhow!("it has a parent"));
        };
        assert_eq!((&**path, name.as_deref()), ("..", Some("org.shop:all")));
        assert_eq!(version.as_deref(), Some("2"));
        let of = said.dependencies.iter().map(|one| (&*one.package, one.version.clone(), one.line));
        assert_eq!(
            of.take(4).collect::<Vec<_>>(),
            [
                ("org.shop:db", is("2"), 6),
                ("x:one", is("1.5"), 8),
                ("x:two", Version::Unknown, 9),
                ("x:three", Version::Unknown, 10),
            ]
        );
        assert_eq!(said.dependencies[3].purpose, Some(Purpose::Development));
        Ok(())
    }

    #[test]
    fn inherits_first_and_fills_in_then() -> Result<()> {
        let said = Maven::manifest(&Text::from(TEXT), &[Text::from(ABOVE)])?;
        let versions = said.dependencies.iter().map(|one| one.version.clone());
        let versions: Vec<Version> = versions.collect();
        // `c` is its own in what is managed above, too; with another classifier it is not managed.
        assert_eq!(versions[2..], [is("7"), Version::Unknown, is("4.5"), Version::Unknown]);
        assert_eq!(said.dependencies[4].purpose, Some(Purpose::Development));
        Ok(())
    }
}
