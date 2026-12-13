fn choose<A, B, C>(a: A, b: B, c: C) -> A {
    a
}

fn apply<A, B>(a: A, b: B) -> A {
    choose(a, b, 9)
}

fn wrap<A, B>(a: A, b: B) -> A {
    apply(a, b)
}

fn multi() -> i64 {
    wrap(11, 1.5)
}
