use std::collections::BTreeMap;

use pack::{Dependency, Line, Name, Purpose, Requirement, Source};
use roxmltree::{Document, Node};

use crate::pom::Element;

/// The child project followed by its supplied parents, nearest first.
/// Resolve inherited properties in the child's context. A profile that could
/// change a value keeps it unknown.
pub(crate) struct Chain<'a, 'i> {
    projects: Vec<Node<'a, 'i>>,
}

/// Maximum nesting of property references.
const DEPTH: usize = 16;

const MANAGEMENT: &str = "dependencyManagement";

impl<'a, 'i> Chain<'a, 'i> {
    pub(crate) fn of(documents: &'a [Document<'i>]) -> Self {
        Self { projects: documents.iter().map(Document::root_element).collect() }
    }

    /// Resolve the child's coordinate, including an inherited group or version.
    pub(crate) fn own(&self, name: &'static str) -> Option<String> {
        self.filled(self.raw(name)?)
    }

    fn raw(&self, name: &'static str) -> Option<&'a str> {
        let project = self.projects.first()?;
        let parent = || project.child("parent")?.text_of(name).filter(|_| name != "artifactId");
        project.text_of(name).or_else(parent)
    }

    /// `text` with each `${…}` filled in, when all of them are known.
    fn filled(&self, text: &str) -> Option<String> {
        let mut value = String::with_capacity(text.len());
        self.expand(text, DEPTH, &mut value)?;
        Some(value)
    }

    /// Keep unresolved names as written so callers can still identify the dependency.
    fn told(&self, text: &str) -> String {
        self.filled(text).unwrap_or_else(|| text.to_owned())
    }

    fn expand(&self, mut text: &str, depth: usize, output: &mut String) -> Option<()> {
        while let Some((before, rest)) = text.split_once("${") {
            let (name, after) = rest.split_once('}')?;
            output.push_str(before);
            // Bound nested references, including cycles. Adjacent references share the same depth.
            self.expand(self.value(name)?, depth.checked_sub(1)?, output)?;
            text = after;
        }
        output.push_str(text);
        Some(())
    }

    fn value(&self, name: &str) -> Option<&'a str> {
        let parent = || self.projects.first()?.child("parent");
        match name {
            "project.groupId" => self.raw("groupId"),
            "project.artifactId" => self.raw("artifactId"),
            "project.version" => self.raw("version"),
            "project.parent.groupId" => parent()?.text_of("groupId"),
            "project.parent.artifactId" => parent()?.text_of("artifactId"),
            "project.parent.version" => parent()?.text_of("version"),
            _ => self.property(name),
        }
    }

    fn property(&self, name: &str) -> Option<&'a str> {
        let of = |node: &Node<'a, 'i>| {
            let all = node.child("properties")?;
            let mut all = all.children().filter(Node::is_element);
            Some(all.find(|one| one.tag_name().name() == name)?.text().unwrap_or_default().trim())
        };
        let mut profiles = self.projects.iter().copied().flat_map(Element::profiles);
        let varies = profiles.any(|profile| of(&profile).is_some());
        self.projects.iter().find_map(of).filter(|_| !varies)
    }

    /// Index defaults as they are visited. One early match does not require resolving every key.
    pub(crate) fn dependencies(
        &self,
        text: &pack::Text,
        declarations: impl Iterator<Item = Node<'a, 'i>>,
    ) -> Vec<Dependency> {
        // Each miss must stop at the same profile or import, including later lookups.
        let mut defaults = self.management().fuse();
        let mut seen = BTreeMap::new();
        let mut find = |one| {
            let key = self.key(one);
            if let Some(&known) = seen.get(&key) {
                return Some(known);
            }
            defaults.find(|entry| {
                let other = self.key(*entry);
                let found = key == other;
                seen.entry(other).or_insert(*entry);
                found
            })
        };
        declarations
            .map(|one| self.dependency(one, text.line_of(one.range().start), find(one)))
            .collect()
    }

    /// Resolve one dependency in the child project's context.
    fn dependency(&self, one: Node, line: Line, managed: Option<Node>) -> Dependency {
        // An explicit version wins even when its property cannot be resolved.
        let part = |name| self.told(one.text_of(name).unwrap_or_default());
        let inherited = |name| self.filled(managed?.text_of(name)?);
        let version = match one.text_of("version") {
            Some(text) => self.filled(text),
            None => inherited("version"),
        };
        let scope = one.text_of("scope").map(str::to_owned).or_else(|| inherited("scope"));
        Dependency {
            called: Name::Namespaced,
            requirement: Requirement::written(version.as_deref()).unwrap_or(Requirement::Unknown),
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

    /// A profile can replace this project's choices. An import can supply any missing
    /// key before the next parent gets a say.
    fn management(&self) -> impl Iterator<Item = Node<'a, 'i>> {
        let mut imports = false;
        self.projects
            .iter()
            .map_while(move |project| {
                if imports || project.profiles().any(|profile| profile.child(MANAGEMENT).is_some())
                {
                    return None;
                }
                let entries = || project.child(MANAGEMENT).into_iter().flat_map(Element::needed);
                imports = entries().any(|entry| entry.text_of("scope") == Some("import"));
                Some(entries())
            })
            .flatten()
    }

    /// Maven identifies a dependency by group, artifact, type and classifier.
    fn key(&self, one: Node) -> [Option<String>; 4] {
        let text = |name| one.text_of(name).map(|text| self.told(text));
        let kind = text("type").or_else(|| Some("jar".to_owned()));
        [text("groupId"), text("artifactId"), kind, text("classifier")]
    }
}
