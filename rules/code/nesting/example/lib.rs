fn flat(a: u8) {
    if a == 1 {
    } else if a == 2 {
    } else if a == 3 {
        for _ in 0..a {}
    }
}

// linter:allow nesting -- it is as deep as what it reads
#[inline]
fn excused(a: u8) {
    for b in 0..a {
        if b > 1 {
            if b > 2 {}
        }
    }
}

// linter:allow nesting -- nothing here is deep
fn idle() {
    let text = "linter:allow nesting";
}

// linter:allow nothing -- no such rule
// linter:allow nesting
fn deep(a: u8) {
    for b in 0..a {
        if b > 1 {
            match b {
                2 => {}
                _ => {}
            }
        }
    }
}
