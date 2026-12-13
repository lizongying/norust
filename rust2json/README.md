# rust2json helper

一次性、无语义的 Rust → RAST(JSON) 导出器。转译逻辑全部在 Nolang 侧（`norust/src/`），
本 helper 只负责把 `.rs` 交给 `syn` 解析、用 `syn-serde 0.3.2` 序列化为 JSON，并注入两个确定性标记：

- `_syn-serde`: 导出器版本（normalize 阶段据此校验 schema 漂移）
- `_source`: 仅文件名（不含绝对路径，保证 fixture 跨机可复现）

## 用法

```sh
cargo build --release
./target/release/rust2json <input.rs> <output.json>
```

## 重新导出 fixture

从 `norust/` 包目录执行（helper 位于项目根目录的 `rust2json/`）：

```sh
H=../rust2json/target/release/rust2json
$H tests/fixtures/names-lib/input.rs tests/fixtures/names-lib/rast.json
$H tests/fixtures/min-fn/input.rs     tests/fixtures/min-fn/rast.json
$H tests/fixtures/min-struct/input.rs tests/fixtures/min-struct/rast.json
```

> 依赖版本已 pin（syn 2 / syn-serde 0.3.2）。升级导出器必须同步更新 `rast.no` 的
> `SCHEMA-VERSION` 常量与全部 fixture 的 `_syn-serde` 标记，并重跑 golden 测试。

## 溯源与 golden

`_source` 刻意只存 basename（`input.rs`），因此 RAST 本身不携带 crate 版本信息。
fixture 的 crate / 版本 / 原始路径记录在同级的 `tests/fixtures/PROVENANCE.noml`。

每个 fixture 的期望分析结果在 `want.analyze.noml`，由**独立实现按计数契约计算**，
不是拷贝工具输出——golden 是规范，工具输出必须向它收敛。测试 `test-rast.no` 读取
golden 后逐字段比对；篡改任一 golden 值都会导致测试失败。

schema 校验失败（版本漂移）的负向样例是 `fixtures/bad-schema/`，其 `rast.json`
由 `min-fn` 人工改 `_syn-serde` 为 `0.3.1` 得到，不参与重导验证。
