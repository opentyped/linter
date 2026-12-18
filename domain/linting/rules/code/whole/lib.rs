//! `whole`: a type is written whole in the file that declares it. What is written for it elsewhere in its package, an
//! `impl` of it or a method with it as receiver, is in that file too: who reads the type reads all it can do there.
//!
//! ```kdl
//! whole "struct|enum|union|trait" path="**/*.rs"
//! ```
//!
//! Its argument is the kinds of types it holds to it. A file that grows long by it is no fault: a type too large is
//! several, each in a file of its own. What another package writes for it, as its own trait, cannot be moved, and is
//! left.

use sdk::{Config, Declaration, Filter, Finding, Kind, Kinds, Place, Project, Selection, Verdict};

fn check(config: &Config, place: &Place, project: &Project) -> Verdict {
    let kinds: Kinds = config.word()?.parse()?;
    project.languages().admit(&kinds, place)?;
    let path: Option<String> = config.prop("path")?;
    let Selection { paths, findings: mut found } = Filter::from(path).select(&place.code);
    let files = paths.iter().map(|path| project.file(path));
    for file in files {
        let types = project
            .code(file.path)
            .declarations()
            .into_iter()
            .filter(|it| kinds.has(it.symbol.kind));
        for of in types {
            found.extend(away(project, &of).iter().map(|member| apart(&of, member)));
        }
    }
    Ok(found)
}

/// What is written for `of` in another file of its package; of an `impl` there, the `impl` alone, and not each of
/// its methods again.
fn away(project: &Project, of: &Declaration) -> Vec<Declaration> {
    let members = project.members(of).into_iter();
    let away: Vec<Declaration> = members
        .filter(|member| {
            member.symbol.path != of.symbol.path
                && project.joins(&of.symbol.path, &member.symbol.path)
        })
        .collect();
    let told = |member: &Declaration| {
        member.parent.is_none_or(|parent| !away.iter().any(|it| it.id == parent))
    };
    away.iter().filter(|member| told(member)).cloned().collect()
}

/// That `member` is written apart from `of`.
fn apart(of: &Declaration, member: &Declaration) -> Finding {
    let what = if member.symbol.kind == Kind::Impl {
        "an `impl`".to_owned()
    } else {
        format!("`{}`", member.symbol.name)
    };
    let message = format!("{what} of `{}` is written apart from it", of.symbol.name);
    Finding::at(&member.symbol.path, member.span.first, message)
        .hint(format!("write it in {}, beside `{}`", of.symbol.path, of.symbol.name))
}

sdk::rule!(check);
