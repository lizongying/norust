trait Double {
    fn double(&self) -> i64;
}

struct Boxed {
    n: i64,
}

impl Double for Boxed {
    fn double(&self) -> i64 {
        self.n * 2
    }
}

fn apply_closure(x: i64) -> i64 {
    let f = |v| v + x;
    f(3)
}

fn iter_sum(n: i64) -> i64 {
    let mut s = 0;
    for v in (0..n).map(|x| x + 1) {
        s += v;
    }
    s
}
