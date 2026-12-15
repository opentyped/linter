//! What a `tsconfig.json` or `jsconfig.json` calls files of the project:
//! <https://www.typescriptlang.org/tsconfig/#paths>.

use anyhow::Result;
use pack::{
    Alias, Aliasing,
    json::{self, said},
};

pub(crate) fn aliases(text: &str) -> Result<Aliasing> {
    let document = json::relaxed(text)?;
    let options = json::get(&document, "compilerOptions");
    let paths = options.and_then(|options| json::get(options, "paths"));
    let names = paths.map(|paths| {
        let rows = json::rows(text, paths).map(|(name, _, all)| Alias {
            name: name.to_owned(),
            paths: json::items(all).filter_map(json::text).map(str::to_owned).collect(),
        });
        rows.collect()
    });
    // One, or a list of them.
    let extends = json::get(&document, "extends");
    let extends = extends
        .into_iter()
        .flat_map(|all| json::text(all).into_iter().chain(json::items(all).filter_map(json::text)));
    let refers = json::get(&document, "references").into_iter().flat_map(json::items);
    Ok(Aliasing {
        extends: extends.map(str::to_owned).collect(),
        refers: refers.filter_map(|one| said(one, "path")).map(str::to_owned).collect(),
        base: options.and_then(|options| said(options, "baseUrl")).map(str::to_owned),
        names,
    })
}

#[cfg(test)]
mod tests {
    use super::aliases;

    #[test]
    fn reads_what_tsc_does() -> anyhow::Result<()> {
        let said = aliases(
            r#"{ // a comment
            "extends": "./base.json", "references": [{ "path": "./app" }],
            "compilerOptions": { "baseUrl": ".", "paths": { "@/*": ["./src/*", "./old/*"], }, }, }"#,
        )?;
        assert_eq!((said.extends, said.refers), (vec!["./base.json".into()], vec!["./app".into()]));
        assert_eq!(said.base.as_deref(), Some("."));
        let names = said.names.unwrap_or_default();
        assert_eq!((&*names[0].name, names[0].paths.len()), ("@/*", 2));
        let several = aliases(r#"{ "extends": ["./a", "./b"] }"#)?;
        assert_eq!((several.extends.len(), several.names), (2, None));
        Ok(())
    }
}
