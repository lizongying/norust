// P26 fixture: 元组
// Nolang 无元组，rust2no 把 `let t = (a, b)` / `let (x, y) = t` / `t.0`
// 全部退化成独立的局部变量（等价于「直接定义 a、b」）。
// 期望输出由 rustc -O 独立跑出，见 PROVENANCE.noml。

fn pair_sum(a: i64, b: i64) -> i64 {
    let t = (a, b);
    let (x, y) = t;
    x + y
}

fn swap_sum(a: i64, b: i64) -> i64 {
    let (x, y) = (b, a);
    x + y
}

fn offset_sum(a: i64, b: i64) -> i64 {
    let t = (a + 1, b * 2);
    t.0 + t.1
}

fn second_only(a: i64, b: i64) -> i64 {
    let t = (a, b);
    let s = t.1;
    s
}

fn two_steps(a: i64) -> i64 {
    let t = (a, a + 1);
    let (first, second) = t;
    let u = (second, first);
    u.0 * 2 + u.1
}

fn float_pair(x: f64, y: f64) -> f64 {
    let t = (x, y);
    let (m, n) = t;
    m + n
}
