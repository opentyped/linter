//! `markdown`: allow Markdown only at approved paths and limit each file to `max` bytes.
//!
//! ```kdl
//! markdown max=4096 { allow "README.md" "example/**/README.md" }
//! ```
//!
//! Use `allow` globs to match full, case-sensitive paths from the repository root. Omit `allow` to
//! forbid all Markdown. Allowed files must be regular files.
//!
//! The check matches final extensions `.md`, `.markdown`, `.mdx`, `.mdown`, `.mkdn`, `.mkdown`,
//! `.mkd`, `.mdwn`, `.mdtxt`, `.mdtext`, `.rmd` and `.qmd` regardless of case. It covers tracked
//! files and untracked files Git would add, excluding paths ignored by the spec. Findings cannot be
//! waived.

use std::fs;

use path::Glob;
use sdk::{Context, Finding, Path, Refusal, Setting, Verdict};

struct Markdown {
    max: u64,
    allow: Vec<Glob>,
}

impl Markdown {
    fn read(setting: &Setting) -> Result<Self, Refusal> {
        let max = setting.property("max")?;
        let mut allow = Vec::new();
        for line in setting.inside() {
            if line.name() != "allow" {
                return Err(format!("`markdown` takes `allow`, not `{}`", line.name()).into());
            }
            for text in line.texts()? {
                let glob = text
                    .parse()
                    .map_err(|why| format!("invalid Markdown allow pattern `{text}`: {why}"))?;
                allow.push(glob);
            }
        }
        Ok(Self { max, allow })
    }

    fn violation(&self, path: &Path) -> Option<Finding> {
        if !self.allow.iter().any(|glob| glob.matches(path.text())) {
            return Some(Finding::at(path, None, "Markdown is not allowed here").firm());
        }
        // WASI mounts the repository at /. Count bytes even for non-UTF-8 files.
        let file = std::path::Path::new("/").join(path.text());
        let message = match fs::symlink_metadata(file) {
            Ok(info) if info.is_file() && info.len() <= self.max => return None,
            Ok(info) if info.is_file() => {
                format!("Markdown is {} bytes, more than {}", info.len(), self.max)
            }
            Ok(_) => "expected a regular Markdown file".to_owned(),
            Err(error) => format!("cannot check Markdown size: {error}"),
        };
        Some(Finding::at(path, None, message).firm())
    }
}

fn markdown(path: &Path) -> bool {
    let Some((_, extension)) = path.name().rsplit_once('.') else { return false };
    matches!(
        extension.to_ascii_lowercase().as_str(),
        "md" | "markdown"
            | "mdx"
            | "mdown"
            | "mkdn"
            | "mkdown"
            | "mkd"
            | "mdwn"
            | "mdtxt"
            | "mdtext"
            | "rmd"
            | "qmd"
    )
}

fn check(ctx: &Context) -> Verdict {
    let policy = Markdown::read(&ctx.setting)?;
    let files = ctx.area.files.iter().filter(|path| markdown(path));
    Ok(files.filter_map(|path| policy.violation(path)).collect())
}

sdk::rule!(check);

#[cfg(test)]
mod tests {
    use sdk::{Path, contract::Request, serve};

    use super::{check, markdown};

    #[test]
    fn denies_tracked_and_untracked_files_once_each_without_allow() -> Result<(), String> {
        let request = Request {
            config: r#"{"name":"markdown","arguments":[],"properties":{"max":4096},"inside":[]}"#
                .into(),
            layers: vec![],
            beside: vec![],
            within: vec![],
            instances: vec![String::new()],
            files: vec!["README.md".into(), "new.MDX".into(), "notes.txt".into()],
            sources: vec![],
            untracked: vec!["new.MDX".into()],
        };
        let found = serve(check, request)?;
        assert!(found.iter().all(|finding| finding.firm));
        let paths = found.iter().map(|finding| finding.path.as_str()).collect::<Vec<_>>();
        assert_eq!(paths, ["README.md", "new.MDX"]);
        Ok(())
    }

    #[test]
    fn recognizes_only_the_final_suffix() {
        for suffix in [
            "MD", "MarkDown", "MDX", "MDown", "MkDn", "MkDown", "MKD", "MDwn", "MDtxt", "MdText",
            "Rmd", "Qmd",
        ] {
            assert!(markdown(&Path::from(format!("notes.{suffix}"))), "{suffix}");
        }
        for other in ["md", "notes.md/file", "notes.mdx.ts", "notes.markdown~"] {
            assert!(!markdown(&Path::from(other)), "{other}");
        }
    }
}
