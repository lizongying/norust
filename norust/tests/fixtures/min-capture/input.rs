struct Acc {
    base: i64,
}

fn capture_struct(base: i64, x: i64) -> i64 {
    let acc = Acc { base: base };
    let f = |v| acc.base + v;
    f(x)
}
