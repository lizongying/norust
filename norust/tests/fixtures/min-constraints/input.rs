trait Summary {
    type Output;
    fn score(&self) -> i64;
}

struct Item {
    v: i64,
}

impl Summary for Item {
    type Output = i64;

    fn score(&self) -> i64 {
        self.v
    }
}

fn total(v: i64) -> i64 {
    let item = Item { v: v };
    item.score()
}

fn capped<T>(v: i64) -> i64
where
    T: Summary<Output = i64>,
{
    v + 1
}
