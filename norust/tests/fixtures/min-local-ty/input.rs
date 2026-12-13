struct Holder<T> {
    value: T,
}

impl<T: Copy> Holder<T> {
    fn wrap(value: T) -> Self {
        Holder { value: value }
    }

    fn value_of(&self) -> T {
        self.value
    }

    fn via_local(other: T) -> T {
        let h = Holder::wrap(other);
        let v = h.value_of();
        second(v, other)
    }
}

fn second<A: Copy>(a: A, b: A) -> A {
    a
}

fn int_via_local() -> i64 {
    Holder::via_local(3)
}

fn float_via_local() -> f64 {
    Holder::via_local(0.5)
}

fn local_int() -> i64 {
    let a = second(4, 5);
    second(a, 6)
}

fn local_float() -> f64 {
    let a = second(1.5, 2.5);
    second(a, 3.5)
}
