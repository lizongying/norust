fn ratio(a: f64, b: f64) -> f64 {
    a / b
}

fn scale(x: f64) -> f64 {
    x * 2.5
}

fn shift(x: f64) -> f64 {
    x - 1.25
}

fn affine(x: f64) -> f64 {
    x * 3.0 + 1.5
}

fn per(n: i64) -> f64 {
    let k = n as f64;
    1.0 / k
}

fn harmonic(n: i64) -> f64 {
    let mut s = 0.0;
    let mut i = 1;
    while i <= n {
        s += 1.0 / (i as f64);
        i += 1;
    }
    s
}

fn ramp(n: i64) -> f64 {
    let mut s = 0.0;
    for i in 0..n {
        s += (i as f64) / 4.0;
    }
    s
}
