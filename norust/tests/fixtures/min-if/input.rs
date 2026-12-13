pub fn max_of(a: i64, b: i64) -> i64 {
    if a > b { a } else { b }
}

pub fn bump_max(a: i64, b: i64) -> i64 {
    let t = if a > b { a } else { b };
    t + 1
}
