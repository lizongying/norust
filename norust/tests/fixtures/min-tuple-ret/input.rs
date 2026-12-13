fn pair(a: i64, b: i64) -> (i64, i64) {
    (a, b)
}

fn pair_sum(a: i64, b: i64) -> i64 {
    let (x, y) = pair(a, b);
    x + y
}

fn swapped_sum(a: i64, b: i64) -> i64 {
    let (x, y) = pair(b, a);
    x + y
}

fn hold_sum(a: i64, b: i64) -> i64 {
    let t = pair(a, b);
    t.0 + t.1
}

fn early(a: i64) -> (i64, i64) {
    if a > 3 {
        return (1, 2);
    }
    (a, a + 1)
}

fn early_sum(a: i64) -> i64 {
    let (x, y) = early(a);
    x + y
}

fn fracs(x: f64) -> (f64, f64) {
    let half = x * 0.5;
    (half, x + half)
}

fn frac_sum(x: f64) -> f64 {
    let (p, q) = fracs(x);
    p + q
}

fn frac_gap(x: f64) -> f64 {
    let t = fracs(x);
    t.1 - t.0
}

fn echo(a: i64, b: i64) -> (i64, i64) {
    pair(a, b)
}

fn echo_sum(a: i64, b: i64) -> i64 {
    let (x, y) = echo(a, b);
    x * 2 + y
}
