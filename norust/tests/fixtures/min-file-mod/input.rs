// min-file-mod: external file module graph
// Root declares `mod math;`; math.rs holds the module body.
mod math;

pub fn scale(n: i64) -> i64 {
    math::double(n)
}

pub fn mix(a: i64, b: i64) -> i64 {
    math::add(math::double(a), b)
}
