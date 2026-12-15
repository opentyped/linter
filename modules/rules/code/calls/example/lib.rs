fn run(a: Option<u8>) {
    a
        .unwrap();
    a.unwrap_or(1);
    std::process::exit(1);
}

#[test]
fn may() {
    Some(1).unwrap();
}
