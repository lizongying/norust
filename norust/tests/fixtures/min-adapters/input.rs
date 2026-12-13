fn filter_sum(n: i64) -> i64 {
    let mut s = 0;
    for v in (0..n).filter(|x| x % 2 == 0) {
        s += v;
    }
    s
}

fn fold_sum(n: i64) -> i64 {
    (0..n).fold(0, |acc, x| acc + x)
}

fn collect_even(n: i64) -> Vec<i64> {
    (0..n).filter(|x| x % 2 == 0).collect()
}
