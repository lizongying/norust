struct Wrapper<T> {
    value: T,
    tag: i64,
}

impl<T: Copy> Wrapper<T> {
    fn new(value: T, tag: i64) -> Self {
        Wrapper { value: value, tag: tag }
    }

    fn get(&self) -> T {
        self.value
    }

    fn tag_of(&self) -> i64 {
        self.tag
    }
}

fn wrap_int(n: i64) -> i64 {
    let w = Wrapper::new(n, 1);
    w.get() + w.tag_of()
}

fn wrap_float(x: f64) -> f64 {
    let w = Wrapper::new(x, 2);
    w.get()
}

fn literal_int(n: i64) -> i64 {
    let w = Wrapper { value: n, tag: 3 };
    w.get()
}
