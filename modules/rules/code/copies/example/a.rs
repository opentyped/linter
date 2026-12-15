fn one(list: &[u32]) -> u32 {
    let mut sum = 0;
    for one in list {
        sum += start(*one);
    }
    end(sum)
}
