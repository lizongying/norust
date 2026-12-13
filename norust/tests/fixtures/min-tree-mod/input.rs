mod outer;

pub fn scale(n: i64) -> i64 {
    outer::inner::double(n)
}

pub fn mix(a: i64, b: i64) -> i64 {
    outer::inner::add(outer::inner::double(a), b)
}
