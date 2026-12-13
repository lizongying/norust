pub fn sum_to(n: i64) -> i64 {
    let mut s = 0;
    let mut i = 1;
    while i <= n {
        s = s + i;
        i = i + 1;
    }
    s
}

pub fn countdown(mut n: i64) -> i64 {
    let mut c = 0;
    while n > 0 {
        c = c + 1;
        n = n - 1;
    }
    c
}
