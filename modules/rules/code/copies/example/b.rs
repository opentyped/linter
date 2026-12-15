fn other(list: &[u32]) -> u32 {
    before();
    if list.len() > 1 {
        // Further in, and with a comment.
        let mut sum = 0;

        for one in list {
            sum += start(*one);
        }
        end(sum)
    }
    after();
    and_then();
    at_last()
}

fn alike(list: &[u32]) -> u32 {
    let mut sum = 1;
    for one in list {
        sum -= start(*one);
    }
    end(sum)
}

#[cfg(test)]
mod tests {
    fn again(list: &[u32]) -> u32 {
        let mut sum = 0;
        for one in list {
            sum += start(*one);
        }
        end(sum)
    }
}
