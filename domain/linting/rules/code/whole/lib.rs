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
    Declaration, Filter, Finding, Place, Programs, Repository, Setting, Verdict,
    declaration::{Kind, Kinds},
    filter::Selection,
};

fn check(setting: &Setting, place: &Place, repository: &Repository, _: &Programs) -> Verdict {
    let kinds: Kinds = setting.argument()?.parse()?;
    repository.languages().admit(&kinds, place)?;
    let path: Option<String> = setting.property("path")?;
    let Selection { paths, findings: mut found } = Filter::from(path).select(&place.code);
    for path in &paths {
        let types =
            repository.code(path).declarations().into_iter().filter(|it| kinds.has(it.symbol.kind));
        for of in types {
            found.extend(away(repository, &of).iter().map(|member| apart(&of, member)));
        }
    }
    Ok(found)
}

/// What is written for `of` in another file of its package; of an `impl` there, the `impl` alone, and not each of
/// its methods again.
fn away(repository: &Repository, of: &Declaration) -> Vec<Declaration> {
    let members = repository.members(of).into_iter();
    let away: Vec<Declaration> = members
        .filter(|member| {
            member.symbol.path != of.symbol.path
                && repository.file(&of.symbol.path).home()
                    == repository.file(&member.symbol.path).home()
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
