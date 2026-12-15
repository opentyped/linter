pub struct Order;

fn log() {
    trace!(target: crate::api::NAME);
}

#[cfg(test)]
mod tests {
    use crate::api::anything;
}
