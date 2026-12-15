pub trait Store {
    fn load(&self);
    fn save(&self);
}

pub fn get_one(conn: &mut db::Conn) -> Result<u8, ()> {
    Ok(1)
}

pub fn take(id: u8, b: u8, c: u8) -> u8 {
    let long = id;

    long
}

#[derive(Debug)]
struct Other {
    a: u8,
    b: u8,
}

#[cfg(test)]
mod tests {
    pub fn anything() {}
}

enum State {
    On,
}

impl State {
    fn one(&self, _: u8, _: u8) {}

    fn two(&self) {}
}
