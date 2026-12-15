fn run() {
    std::process::Command::new("ls");
}

#[cfg(test)]
mod tests {
    use std::process::Command;
}

fn rooted() {
    ::std::process::Command::new("ls");
}
