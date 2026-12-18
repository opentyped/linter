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

use sdk::{
    Config, Declaration, Filter, Finding, Kind, Line, Path, Place, Project, Selection, Verdict,
};

fn check(config: &Config, place: &Place, project: &Project) -> Verdict {
    let kinds = project.kinds(config.word()?, place)?;
    let path: Option<String> = config.prop("path")?;
    let Selection { paths, findings: mut found } = Filter::from(path).select(&place.code);
    let files = paths.iter().map(|path| project.file(path));
    for file in files {
        let types =
            file.declarations().into_iter().filter(|it| word::matches(&kinds, it.kind.word()));
        for of in types {
            found.extend(away(project, &of).iter().map(|member| apart(&of, member)));
        }
    }
    Ok(found)
}

/// What is written for `of` in another file of its package; of an `impl` there, the `impl` alone, and not each of
/// its methods again.
fn away(project: &Project, of: &Declaration) -> Vec<Declaration> {
    let members = of.members().into_iter();
    let away: Vec<Declaration> = members
        .filter(|member| {
            let (of, member) = (Path::from(of.path.as_str()), Path::from(member.path.as_str()));
            member != of && project.joins(&of, &member)
        })
        .collect();
    let told = |member: &Declaration| {
        member.parent.is_none_or(|parent| !away.iter().any(|it| it.id == parent))
    };
    away.iter().filter(|member| told(member)).cloned().collect()
}

/// That `member` is written apart from `of`.
fn apart(of: &Declaration, member: &Declaration) -> Finding {
    let what = if member.kind == Kind::Impl {
        "an `impl`".to_owned()
    } else {
        format!("`{}`", member.name)
    };
    let message = format!("{what} of `{}` is written apart from it", of.name);
    Finding::at(&Path::from(member.path.as_str()), Line::from(member.line), message)
        .hint(format!("write it in {}, beside `{}`", of.path, of.name))
}

sdk::rule!(check);
