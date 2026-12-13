struct Holder<T> {
    value: T,
    tag: i64,
}

impl<T: Copy> Holder<T> {
    fn make(v: T, t: i64) -> Self {
        Holder { value: v, tag: t }
    }

    fn value_of(&self) -> T {
        self.value
    }
}

fn same<A: Copy>(x: A) -> A {
    x
}

fn field_generic() -> i64 {
    let h = Holder::make(4, 9);
    let v = h.value;
    same(v)
}

fn field_concrete() -> i64 {
    let h = Holder::make(4, 9);
    let t = h.tag;
    same(t)
}

fn field_float() -> f64 {
    let h = Holder::make(1.5, 2);
    let v = h.value;
    same(v)
}

fn field_method() -> f64 {
    let h = Holder::make(0.25, 8);
    let v = h.value_of();
    same(v)
}

fn if_expr(flag: bool) -> i64 {
    let h = Holder::make(6, 3);
    let v = if flag { h.value } else { h.tag };
    same(v)
}

fn binary_expr(a: i64) -> i64 {
    let h = Holder::make(a, 2);
    let v = h.value * 3 + h.tag;
    same(v)
}

fn unary_neg(x: f64) -> f64 {
    let y = -x;
    same(y)
}

fn cast_int(x: f64) -> i64 {
    let y = x as i64;
    same(y)
}

fn annotated(a: i64) -> i64 {
    let v: i64 = a;
    same(v)
}
