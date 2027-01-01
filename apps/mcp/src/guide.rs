//! What a session is told on connecting.

const GUIDE: &str = include_str!("guide.txt");

pub(super) fn instructions(assignment: Option<&str>) -> String {
    match assignment {
        Some(id) => format!(
            "Work only on assignment {id}. Call workflow_brief and follow the returned Markdown."
        ),
        None => GUIDE.into(),
    }
}
