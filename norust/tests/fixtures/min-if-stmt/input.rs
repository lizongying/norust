pub fn classify(a: i64, b: i64) -> i64 {
    if a > b {
        return 1;
    } else {
        return 2;
    }
}

pub fn abs_if(x: i64) -> i64 {
    if x < 0 {
        return 0 - x;
    }
    x
}
