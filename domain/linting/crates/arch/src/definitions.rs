use anyhow::Result;
use lang::Definition;
use source::Modules;
use spec::Language;

/// Each of `languages` of a spec, where it is and what its file defines, in their order; each read from `modules`
/// only when it is come to.
pub(crate) fn definitions<'a>(
    languages: impl IntoIterator<Item = &'a Language> + 'a,
    modules: &'a Modules,
) -> impl Iterator<Item = Result<(&'a str, Definition)>> + 'a {
    languages.into_iter().map(|language| {
        let location = language.location().as_str();
        Ok((location, modules.definition(location)?))
    })
}
