//! Runs of bytes of a file's text, asked which holds what.

use crate::Span;

/// Runs of bytes of a file's text, in the order they start.
#[derive(Clone, Debug, Default)]
pub(crate) struct Spans {
    /// Each, in the order they start.
    all: Vec<Span>,
    /// Of each, the furthest any of those up to it ends: what is held at most from there.
    reach: Vec<usize>,
}

impl Spans {
    /// Whether one of them holds all of `span`.
    pub(crate) fn hold(&self, span: Span) -> bool {
        let before = self.all.partition_point(|one| one.start <= span.start);
        before.checked_sub(1).is_some_and(|last| span.end <= self.reach[last])
    }

    /// Whether one of them is all in `span`.
    pub(crate) fn inside(&self, span: Span) -> bool {
        let first = self.all.partition_point(|one| one.start < span.start);
        let from = self.all[first..].iter().take_while(|one| one.start <= span.end);
        from.into_iter().any(|one| one.end <= span.end)
    }
}

impl FromIterator<Span> for Spans {
    fn from_iter<T: IntoIterator<Item = Span>>(iter: T) -> Self {
        let mut all: Vec<Span> = iter.into_iter().collect();
        all.sort_by_key(|one| one.start);
        let ends = all.iter().scan(0, |reach, one| {
            *reach = (*reach).max(one.end);
            Some(*reach)
        });
        let reach = ends.collect();
        Self { all, reach }
    }
}

#[cfg(test)]
mod tests {
    use super::Spans;
    use crate::Span;

    #[test]
    fn an_outer_one_holds_what_an_inner_one_ends_before() {
        let spans: Spans =
            [Span::from(10..20), Span::from(0..100), Span::from(12..14)].into_iter().collect();
        assert!(spans.hold(Span::from(15..30)));
        assert!(!spans.hold(Span::from(90..110)));
        assert!(spans.inside(Span::from(11..15)));
        assert!(!spans.inside(Span::from(11..13)));
    }
}
