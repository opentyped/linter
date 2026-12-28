// stopslop:allow-file once -- each manager has words of its own, and some are the same
use roxmltree::Node;

/// What is asked of an element of a POM, by the local names of what is in it: a `pom.xml` may be in
/// Maven's namespace, or in none.
pub(crate) trait Element<'a, 'i: 'a>: Sized {
    /// Each `name` right inside it.
    fn all(&self, name: &'static str) -> impl Iterator<Item = Node<'a, 'i>>;

    /// Its text, when it has any.
    fn said(&self) -> Option<&'a str>;

    /// The first `name` right inside it.
    fn child(&self, name: &'static str) -> Option<Node<'a, 'i>> {
        self.all(name).next()
    }

    /// The text of that.
    fn text_of(&self, name: &'static str) -> Option<&'a str> {
        self.child(name)?.said()
    }

    /// Each `one` in its `list`.
    fn listed(&self, list: &'static str, one: &'static str) -> Vec<Node<'a, 'i>> {
        self.child(list).into_iter().flat_map(|list| list.all(one).collect::<Vec<_>>()).collect()
    }

    fn needed(&self) -> Vec<Node<'a, 'i>> {
        self.listed("dependencies", "dependency")
    }

    fn profiles(&self) -> Vec<Node<'a, 'i>> {
        self.listed("profiles", "profile")
    }
}

impl<'a, 'i> Element<'a, 'i> for Node<'a, 'i> {
    fn all(&self, name: &'static str) -> impl Iterator<Item = Node<'a, 'i>> {
        self.children().filter(move |child| child.is_element() && child.tag_name().name() == name)
    }

    fn said(&self) -> Option<&'a str> {
        self.text().map(str::trim).filter(|text| !text.is_empty())
    }
}
