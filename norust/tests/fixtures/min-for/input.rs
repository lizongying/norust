pub fn sum_range(n: i64) -> i64 {
    let mut s = 0;
    for i in 0..n {
        s = s + i;
    }
    s
}

pub fn range_from(a: i64, b: i64) -> i64 {
    let mut s = 0;
    for i in a..b {
        s = s + i;
    }
    s
}
