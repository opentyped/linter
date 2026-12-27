pub fn double(value: u32) -> u32 {
    value * 2
}

pub fn total(values: &[u32]) -> u32 {
    let mut sum = 0;
    for value in values {
        sum += value;
    }
    sum
}
