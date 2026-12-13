fn identity<T>(x: T) -> T {
    x
}

fn nested<T>(x: T) -> T {
    identity(identity(x))
}

fn mono() -> i64 {
    nested(7)
}
