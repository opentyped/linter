/// The line `offset` is on in `text`, from 1.
#[must_use]
pub fn line(text: &str, offset: usize) -> u32 {
    text.as_bytes()[..offset.min(text.len())].split(|byte| *byte == b'\n').count() as u32
}
