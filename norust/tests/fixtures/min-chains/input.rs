fn map_filter_sum(n: i64) -> i64 {
    let mut s = 0;
    for v in (0..n).map(|x| x + 1).filter(|x| x % 2 == 0) {
        s += v;
    }
    s
}

fn map_collect(n: i64) -> Vec<i64> {
    (0..n).map(|x| x * 2).collect()
}
