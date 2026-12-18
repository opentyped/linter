use crate::Layout;

impl Default for Layout {
    /// No source roots, programs or entries: a pack says those it has.
    fn default() -> Self {
        Self { roots: Vec::new(), programs: Vec::new(), entries: Vec::new() }
    }
}
