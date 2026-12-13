trait Scalable {
    type Output;
    fn scale(&self, k: i64) -> i64;
}

struct Meter {
    v: i64,
}

impl Scalable for Meter {
    type Output = i64;

    fn scale(&self, k: i64) -> i64 {
        self.v * k
    }
}

fn generic_scale(n: i64) -> i64 {
    let m = Meter { v: n };
    m.scale(3)
}
