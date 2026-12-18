use anyhow::Result;
use lang::Definition;
use source::Modules;
use spec::Draft;

/// Each language `spec` names, where it is and what its file defines, in the order written; each read from
/// `modules` only when it is come to.
pub(crate) fn definitions<'a>(
    spec: &'a Draft,
    modules: &'a Modules,
) -> impl Iterator<Item = Result<(&'a str, Definition)>> + 'a {
    spec.languages().iter().map(|language| {
        let location = language.location().as_str();
        Ok((location, modules.definition(location)?))
    })
}
