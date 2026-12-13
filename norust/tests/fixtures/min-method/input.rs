struct Num { n: i64 }

impl Num {
    fn twice(&self) -> i64 {
        self.n * 2
    }

    fn bump(&mut self, x: i64) {
        self.n = self.n + x
    }
}

pub fn double(n: i64) -> i64 {
    let c = Num { n: n };
    c.twice()
}

pub fn bumped(n: i64, x: i64) -> i64 {
    let mut c = Num { n: n };
    c.bump(x);
    c.n
}
