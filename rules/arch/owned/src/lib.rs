//! `owned`: every source file here is in one of the layers here. At the top of the spec, in
//! any layer; inside a layer, in one inside it.

use kit::{Config, Finding, Project, Result, Rule};

struct Owned;

impl Rule for Owned {
    fn check(_: &Config, project: &Project) -> Result {
        let depth = project.layers.len();
        let lost = project.sources.iter().filter(|path| project.places(path).len() <= depth);
        let tell = |path: &String| Finding {
            hint: Some("move it into a layer, or name its layer in arch.spec".to_owned()),
            ..kit::finding(path, None, "is in no layer".to_owned())
        };
        Ok(lost.map(tell).collect())
    }
}

kit::rule!(Owned);
