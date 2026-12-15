use crate::db::conn::{self, Conn};

pub const LIMIT: u32 = 3;

pub struct Wallet {
    pub total: u32,
}

impl Wallet {
    // Keeps it.
    pub fn save(&self, conn: &Conn, count: u32) -> u32 {
        if count > 1 {
            return 1;
        } else if count > 0 {
            check(count);
        } else {
            check(2);
        }
        for step in 0..count {
            match step {
                1 => check(3),
                _ => check(4),
            }
        }
        let twice = |step: u32| check(step);
        twice(5);
        7
    }

    fn hide(&self) {}
}

fn check(value: u32) {
    conn::open();
}
