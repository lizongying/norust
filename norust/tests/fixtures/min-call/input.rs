pub fn identity(n: i64) -> i64 {
    n
}

pub fn add_one(n: i64) -> i64 {
    n + 1
}

pub fn compose(n: i64) -> i64 {
    identity(add_one(n))
}
