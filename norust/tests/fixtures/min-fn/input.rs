fn rand_num(rng: &mut ThreadRng) -> u16 {
    rng.gen_range(1..10000)
}
