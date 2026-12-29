//! `unique`: require distinct names across the selected declaration kinds in each package.
//!
//! ```kdl
//! unique "struct|enum|class" { local "*Request" "*Response" path="src/routes/**/*.rs" }
//! ```
//!
//! Separate kinds with `|`. The check skips tests and groups files without a manifest together. Use
//! `local` with name patterns and a `path` glob to check matching private names per file. Public
//! names stay package-wide. Rename conflicting declarations or combine them.

use std::collections::BTreeMap;

use sdk::{Area, Context, Filter, Finding, Line, Path, Setting, Verdict, name::Pattern};

fn check(ctx: &Context) -> Verdict {
    let Context { setting, area, repository, .. } = ctx;
    let kinds = ctx.kinds()?;
    let mut first: BTreeMap<(Path, String), (&Path, Line)> = BTreeMap::new();
    let mut found = Vec::new();
    let local = scopes(setting, area, &mut found)?;
    for path in &area.sources {
        // What no manifest has is together in what is checked.
        let package =
            repository.file(path).package.map(|package| package.manifest).unwrap_or_default();
        let declarations = repository.code(path).declarations().into_iter();
        for declaration in declarations.filter(|declaration| kinds.has(declaration.symbol.kind)) {
            let name = &declaration.symbol.name;
            let private = !declaration.public
                && local
                    .get(path)
                    .into_iter()
                    .flatten()
                    .any(|pattern| pattern.find(name.as_str()).is_some());
            let owner = if private { path } else { &package };
            let key = (owner.clone(), name.clone());
            let (there, line) = *first.entry(key).or_insert((path, declaration.span.first));
            if (there, line) == (path, declaration.span.first) {
                continue;
            }
            let message = format!("`{}` is in {there} too", declaration.symbol.name);
            found.push(
                Finding::at(path, declaration.span.first, message)
                    .hint("name each for what it is, or make them one"),
            );
        }
    }
    Ok(found)
}

fn scopes(
    setting: &Setting,
    area: &Area,
    found: &mut Vec<Finding>,
) -> Result<BTreeMap<Path, Vec<Pattern>>, sdk::Refusal> {
    let mut local = BTreeMap::new();
    for scope in setting.inside() {
        if scope.name() != "local" {
            return Err(format!("unexpected unique scope `{}`", scope.name()).into());
        }
        let names = Pattern::from(scope.texts()?);
        if names.is_empty() {
            return Err("local requires a name pattern".into());
        }
        let filter = Filter::from(Some(scope.property::<String>("path")?));
        found.extend(filter.faults(&area.sources));
        for path in filter.select(&area.sources) {
            local.entry(path.clone()).or_insert_with(Vec::new).push(names.clone());
        }
    }
    Ok(local)
}

sdk::rule!(check);
