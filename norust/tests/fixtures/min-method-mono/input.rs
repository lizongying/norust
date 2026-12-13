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

    fn combine(other: T) -> T {
        second(other, other)
    }

    fn wrapped_second(other: T) -> T {
        let h = Holder::wrap(other);
        h.value_of()
    }
}

fn second<A: Copy>(a: A, b: A) -> A {
    b
}

fn int_value() -> i64 {
    let h = Holder::wrap(7);
    h.value_of()
}

fn float_value() -> f64 {
    let h = Holder::wrap(1.25);
    h.value_of()
}

fn combine_int() -> i64 {
    Holder::combine(9)
}

fn wrapped_float() -> f64 {
    Holder::wrapped_second(5.5)
}
