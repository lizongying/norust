fn twice<T>(x: T) -> T {
    x
}

fn wrap2<T>(x: T) -> T {
    twice(x)
}

fn int_use() -> i64 {
    wrap2(4)
}

fn float_use() -> f64 {
    wrap2(2.5)
}
