pub struct Conn;

pub fn open() -> Conn {
    Conn
}

fn again() {
    let open = open();
}

fn never() {
    let open = || Conn;
    open();
}
