use anyhow::Result;
use lang::Definition;
use source::Modules;
use spec::Source;

/// Each of `languages` of a spec, where it is and what its file defines, in their order; each read from `modules`
/// only when it is come to.
pub(crate) fn definitions<'a>(
    languages: impl IntoIterator<Item = &'a Source> + 'a,
    modules: &'a Modules,
) -> impl Iterator<Item = Result<(&'a str, Definition)>> + 'a {
    languages.into_iter().map(|language| {
        let source = language.as_str();
        Ok((source, modules.definition(source)?))
    })
}
