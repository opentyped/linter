// stopslop:allow-file once -- each manager has words of its own, and some are the same
use roxmltree::Node;

/// Read direct children by local name, with or without a Maven namespace.
pub(crate) trait Element<'a, 'i: 'a>: Copy {
    /// Direct children named `name`, in source order.
    fn all(self, name: &'static str) -> impl Iterator<Item = Node<'a, 'i>>;

    /// Its text, when it has any.
    fn said(&self) -> Option<&'a str>;

    /// The first direct child with this name.
    fn child(&self, name: &'static str) -> Option<Node<'a, 'i>> {
        self.all(name).next()
    }

    /// Trimmed text of the first matching child.
    fn text_of(&self, name: &'static str) -> Option<&'a str> {
        self.child(name)?.said()
    }

    /// Entries in the first matching list.
    fn listed(self, list: &'static str, one: &'static str) -> impl Iterator<Item = Node<'a, 'i>> {
        self.child(list).into_iter().flat_map(move |member| member.all(one))
    }

    fn needed(self) -> impl Iterator<Item = Node<'a, 'i>> {
        self.listed("dependencies", "dependency")
    }

    fn profiles(self) -> impl Iterator<Item = Node<'a, 'i>> {
        self.listed("profiles", "profile")
    }
}

impl<'a, 'i> Element<'a, 'i> for Node<'a, 'i> {
    fn all(self, name: &'static str) -> impl Iterator<Item = Node<'a, 'i>> {
        self.children().filter(move |child| child.is_element() && child.tag_name().name() == name)
    }

    fn said(&self) -> Option<&'a str> {
        self.text().map(str::trim).filter(|text| !text.is_empty())
    }
}
