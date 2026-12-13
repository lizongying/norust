fn flat_sum(n: i64) -> i64 {
    let mut s = 0;
    for v in (0..n).flat_map(|x| x..(x + 2)) {
        s += v;
    }
    s
}

fn zip_sum(n: i64) -> i64 {
    let mut s = 0;
    for (a, b) in (0..n).zip(n..(n + n)) {
        s += a + b;
    }
    s
}
