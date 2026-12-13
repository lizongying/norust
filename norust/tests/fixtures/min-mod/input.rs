// min-mod: inline module + qualified call
// Used by P12 to verify mod graph lowering.
pub mod math {
    pub fn double(n: i64) -> i64 {
        n + n
    }

    pub fn add(a: i64, b: i64) -> i64 {
        a + b
    }
}

pub fn scale(n: i64) -> i64 {
    math::double(n)
}

pub fn mix(a: i64, b: i64) -> i64 {
    math::add(math::double(a), b)
}
