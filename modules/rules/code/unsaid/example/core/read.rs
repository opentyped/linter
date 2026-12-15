/// Runs npm, when there is a package.
fn run(name: &str) -> bool {
    name == "go.mod" || name == "npmrc"
}

// Nothing of it here.
fn npm() {}

#[cfg(test)]
mod tests {
    const FILE: &str = "go.mod";
}
