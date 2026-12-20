// linter:allow-file once -- each manager has words of its own, and some are the same
use roxmltree::{Document, Node};

use crate::pom::Element;

/// A project and those it inherits from, the nearest first: what is said in one is filled in
/// with what the first says. Where the project's end and more is above, or a profile says
/// otherwise when it is on, nothing is known.
pub(crate) struct Chain<'a, 'i> {
    projects: Vec<Node<'a, 'i>>,
}

/// What a project says of everything that needs something.
pub(crate) enum Managed {
    As {
        version: Option<String>,
        scope: Option<String>,
    },
    /// Something else may say it.
    Unknown,
    Nowhere,
}

/// How many `${…}` may be made of one another.
const DEPTH: usize = 16;

const MANAGEMENT: &str = "dependencyManagement";

impl<'a, 'i> Chain<'a, 'i> {
    pub(crate) fn of(documents: &'a [Document<'i>]) -> Self {
        Self { projects: documents.iter().map(Document::root_element).collect() }
    }

    /// What the first is itself, or has from its parent: its group and its version.
    pub(crate) fn own(&self, name: &'static str) -> Option<String> {
        self.filled(self.raw(name)?)
    }

    fn raw(&self, name: &'static str) -> Option<&'a str> {
        let project = self.projects.first()?;
        let parent = || project.child("parent")?.text_of(name).filter(|_| name != "artifactId");
        project.text_of(name).or_else(parent)
    }

    /// `text` with each `${…}` filled in, when all of them are known.
    pub(crate) fn filled(&self, text: &str) -> Option<String> {
        self.fill(text, DEPTH)
    }

    /// The same, and as written when not.
    pub(crate) fn told(&self, text: &str) -> String {
        self.filled(text).unwrap_or_else(|| text.to_owned())
    }

    fn fill(&self, text: &str, depth: usize) -> Option<String> {
        let Some((before, rest)) = text.split_once("${") else { return Some(text.to_owned()) };
        let (name, after) = rest.split_once('}')?;
        let parent = || self.projects.first()?.child("parent");
        let value = match name {
            "project.groupId" => self.raw("groupId"),
            "project.artifactId" => self.raw("artifactId"),
            "project.version" => self.raw("version"),
            "project.parent.groupId" => parent()?.text_of("groupId"),
            "project.parent.artifactId" => parent()?.text_of("artifactId"),
            "project.parent.version" => parent()?.text_of("version"),
            _ => self.property(name),
        };
        // One may be made of others, and by mistake of itself.
        let value = self.fill(value?, depth.checked_sub(1)?)?;
        Some(format!("{before}{value}{}", self.fill(after, depth)?))
    }

    fn property(&self, name: &str) -> Option<&'a str> {
        let of = |node: &Node<'a, 'i>| {
            let all = node.child("properties")?;
            let mut all = all.children().filter(Node::is_element);
            Some(all.find(|one| one.tag_name().name() == name)?.text().unwrap_or_default().trim())
        };
        let mut profiles = self.projects.iter().flat_map(Element::profiles);
        let varies = profiles.any(|profile| of(&profile).is_some());
        self.projects.iter().find_map(of).filter(|_| !varies)
    }

    /// What is said of everything that needs what `one` does.
    pub(crate) fn managed(&self, one: Node) -> Managed {
        let key = self.key(one);
        for project in &self.projects {
            let all =
                project.child(MANAGEMENT).map(|all| Element::needed(&all)).unwrap_or_default();
            // One in scope `import` stands for all that another file manages.
            let more = all.iter().any(|it| it.text_of("scope") == Some("import"));
            let varies = project.profiles().iter().any(|one| one.child(MANAGEMENT).is_some());
            let same = all.iter().find(|it| self.key(**it) == key);
            if varies || (more && same.is_none()) {
                return Managed::Unknown;
            }
            if let Some(same) = same {
                let text = |name| self.filled(same.text_of(name)?);
                return Managed::As { version: text("version"), scope: text("scope") };
            }
        }
        let more = self.projects.last().is_some_and(|last| last.child("parent").is_some());
        if more { Managed::Unknown } else { Managed::Nowhere }
    }

    /// What tells one from another: <https://maven.apache.org/pom.html#dependencies>.
    fn key(&self, one: Node) -> [Option<String>; 4] {
        let text = |name| one.text_of(name).map(|text| self.told(text));
        let kind = text("type").or_else(|| Some("jar".to_owned()));
        [text("groupId"), text("artifactId"), kind, text("classifier")]
    }
}
