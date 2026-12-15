mod says;

struct Nothing;

struct Braces {}

struct Parens();

enum Never {}

struct Functions;

impl Functions {
    fn add(a: u8, b: u8) -> u8 {
        a + b
    }
}

struct Email(String);

struct Wallet {
    id: u64,
}

pub struct Deny;

struct Clock;

impl Iterator for Clock {
    type Item = u8;

    fn next(&mut self) -> Option<u8> {
        None
    }
}

// linter:allow empty -- the state of a connection, told apart by the compiler
struct Open;

#[cfg(test)]
struct Fake;

#[derive(Clone, Debug, Default)]
struct Handled;

/// The document.
#[derive(Debug, OpenApi)]
#[openapi(info(title = "x"))]
struct Document;

struct Out;

impl std::io::Write for &Out {}
