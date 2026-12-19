//! What a `pom.xml` says: <https://maven.apache.org/pom.html>.

mod chain;
mod pom;

// linter:allow-file once -- each manager has words of its own, and some are the same
use anyhow::Result;
use chain::{Chain, Managed};
use pack::{
    Dependency, Fit, Line, Manifest, Members, Name, Pack, Parent, Pattern, Place, Purpose,
    Requirement, Source, Text, Version, Workspace,
};
use pom::Element;
use roxmltree::{Document, Node};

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
        let needed = parts.iter().flat_map(Element::needed);
        let modules = parts.iter().flat_map(|part| {
            // Maven 4 calls them so.
            [part.listed("modules", "module"), part.listed("subprojects", "subproject")].concat()
        });
        let modules =
            modules.filter_map(|module| Some(Pattern::Include(module.said()?.to_owned())));
        let name = chain.own("groupId").zip(chain.own("artifactId"));
        let version = Version::written(chain.own("version").as_deref());
        Ok(Manifest {
            // Code names packages of classes, whatever their artifact is called.
            called: None,
            version: version.unwrap_or(Version::Unknown),
            inherits: project.child("parent").map(parent),
            workspace: Some(Workspace::of(Members::of(modules))),
            dependencies: needed.map(|one| dependency(&chain, one)).collect(),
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
}

pack::guest!(Maven);

/// The one in the directory above when nothing is said, and only if it is the one named.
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

fn dependency(chain: &Chain, one: Node) -> Dependency {
    // As written, when part of it is not here: it is needed all the same.
    let part = |name| chain.told(one.text_of(name).unwrap_or_default());
    let managed = chain.managed(one);
    let requirement = match (one.text_of("version"), &managed) {
        (Some(version), _) => Requirement::written(chain.filled(version).as_deref()),
        (None, Managed::As { version, .. }) => Requirement::written(version.as_deref()),
        (None, Managed::Unknown | Managed::Nowhere) => None,
    };
    let scope = one.text_of("scope").map(str::to_owned);
    let scope = scope.or(if let Managed::As { scope, .. } = managed { scope } else { None });
    let line = Line::from(one.document().text_pos_at(one.range().start).row);
    Dependency {
        called: Name::Namespaced,
        requirement: requirement.unwrap_or(Requirement::Unknown),
        purpose: Some(match scope.as_deref() {
            Some("test") => Purpose::Development,
            _ => Purpose::Use,
        }),
        source: match scope.as_deref() {
            Some("system") => Source::Address(part("systemPath")),
            _ => Source::Linked,
        },
        ..Dependency::on(&format!("{}:{}", part("groupId"), part("artifactId")), line)
    }
}

#[cfg(test)]
mod tests {
    use anyhow::Result;
    use pack::{Parent, Place, Purpose, Requirement, Text};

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

    fn is(text: &str) -> Requirement {
        Requirement::Said(text.to_owned())
    }

    #[test]
    fn fills_in_what_it_says_itself() -> Result<()> {
        let said = Maven::manifest(&Text::from(TEXT), &[])?;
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
                ("org.shop:db", is("2"), 6),
                ("x:one", is("1.5"), 8),
                ("x:two", Requirement::Unknown, 9),
                ("x:three", Requirement::Unknown, 10),
            ]
        );
        assert_eq!(said.dependencies[3].purpose, Some(Purpose::Development));
        Ok(())
    }

    #[test]
    fn inherits_first_and_fills_in_then() -> Result<()> {
        let said = Maven::manifest(&Text::from(TEXT), &[Text::from(ABOVE)])?;
        let versions = said.dependencies.iter().map(|one| one.requirement.clone());
        let versions: Vec<_> = versions.collect();
        // `c` is its own in what is managed above, too; with another classifier it is not managed.
        assert_eq!(versions[2..], [is("7"), Requirement::Unknown, is("4.5"), Requirement::Unknown]);
        assert_eq!(said.dependencies[4].purpose, Some(Purpose::Development));
        Ok(())
    }
}
