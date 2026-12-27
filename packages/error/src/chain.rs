/// `error` and each of its causes, outermost first.
pub fn chain<'a>(
    error: &'a (dyn std::error::Error + 'static),
) -> impl Iterator<Item = &'a (dyn std::error::Error + 'static)> {
    std::iter::successors(Some(error), |error| error.source())
}

/// Whether `target` is in `error`'s cause chain: a typed equality check. Works
/// through any error that keeps its causes.
#[must_use]
pub fn is<T: std::error::Error + PartialEq + 'static>(
    error: &(dyn std::error::Error + 'static),
    target: &T,
) -> bool {
    chain(error).any(|cause| cause.downcast_ref::<T>() == Some(target))
}

/// The first `T` in `error`'s cause chain: a typed lookup.
#[must_use]
pub fn find<'a, T: std::error::Error + 'static>(
    error: &'a (dyn std::error::Error + 'static),
) -> Option<&'a T> {
    chain(error).find_map(<dyn std::error::Error>::downcast_ref::<T>)
}
