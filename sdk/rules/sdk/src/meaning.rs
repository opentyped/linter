use std::fmt;

use crate::{Level, Place, Reference, Spelled, Target};

impl Reference {
    /// Whether it names what `glob` is, or something in it: `std::fs` is named by
    /// `std::fs::read`, and `node:child_process` by what is imported from it. An import of
    /// everything in a place outside, `use std::io::*`, names all there is: what is used of it
    /// afterwards does not say where it is from.
    /// What the project only passes on is what it is outside.
    #[must_use]
    pub fn names(&self, glob: &str) -> bool {
        let outside = !matches!(self.target, Target::File(_) | Target::Several(_));
        self.name.is(glob, outside)
            || self.target.is_package(glob)
            || self.origins.iter().any(|one| one.name.is(glob, true) || one.target.is_package(glob))
    }

    /// The packages from outside it is of: its own, or what the project passes on.
    pub fn packages(&self) -> impl Iterator<Item = &String> {
        let targets = self.origins.iter().map(|origin| &origin.target).chain([&self.target]);
        targets.filter_map(
            |target| if let Target::External(name) = target { Some(name) } else { None },
        )
    }

    /// What it names, for a message: with what that is, when the project only passes it on.
    #[must_use]
    pub fn said(&self) -> String {
        let name = format!("`{}`", self.name.text);
        let origins: Vec<String> =
            self.origins.iter().map(|origin| format!("`{}`", origin.name.text)).collect();
        if origins.is_empty() { name } else { format!("{name}, which is {}", origins.join(" or ")) }
    }

    /// Whether it is of something the project declares, by its name alone.
    #[must_use]
    pub fn is_own(&self) -> bool {
        matches!(self.target, Target::File(_)) && self.name.parts.len() == 1
    }
}

impl Target {
    /// The files of the project it may be in: one, or of all of something each, where only what holds
    /// for every one is certain.
    #[must_use]
    pub fn files(&self) -> &[String] {
        match self {
            Self::File(file) => std::slice::from_ref(file),
            Self::Several(files) => files,
            Self::External(_) | Self::Unknown => &[],
        }
    }

    fn is_package(&self, glob: &str) -> bool {
        matches!(self, Self::External(name) if word::matches(glob, name))
    }
}

impl Spelled {
    /// Whether it is what `glob` is, or in that; `outside` the project, whether everything it
    /// stands for could be.
    fn is(&self, glob: &str, outside: bool) -> bool {
        let all = self.text.strip_suffix('*').filter(|_| outside);
        let mut around = self.parts.iter().map(|end| &self.text[..*end as usize]);
        all.is_some_and(|start| word::reaches(glob, start))
            || around.any(|outer| word::matches(glob, outer))
    }
}

impl fmt::Display for Level {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // The same words, in the same order.
        f.write_str(config::Level::ALL[*self as usize].word())
    }
}

impl Place {
    /// Whether what is at `places` is in `layer`: `runtime`, or `runtime/host` inside it.
    #[must_use]
    pub fn are_in(places: &[Self], layer: &str) -> bool {
        let mut places = places.iter();
        layer.split('/').all(|name| places.next().is_some_and(|place| place.layer == name))
    }
}
