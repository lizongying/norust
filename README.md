# norust

[![Test](https://github.com/lizongying/norust/actions/workflows/test.yml/badge.svg)](https://github.com/lizongying/norust/actions/workflows/test.yml)

**rust2no** —— 以 Nolang 编写的 Rust → Nolang 静态转译器。

读入 Rust 源码经 [`rust2json`](rust2json/README.md)（syn-serde）导出的 **syn 2.x AST（JSON）**，经规范化、IR 降低与发射生成 Nolang 源码；语义无法一一对应的节点落为**可定位、可验证、可二次改写的占位符**，并通过多层审核与运行时差分保证转换一致性。

> 这是「审慎转译」工具，不是「语义等价编译器」：目标是可编译、可审计、可增量收敛的 `.no` 输出加显式未决清单，而非宣称 Rust 的所有权 / trait / 宏 / 生命周期已无损落地。Rust 侧只做无语义的源码 → JSON 导出，全部转译逻辑都在 Nolang 侧。

**当前状态**（P0 ~ P28 已实施，版本 `0.0.29-p28`）：

| 项 | 值 |
| --- | --- |
| 编译器 | Nolang `v0.4.60`（`package.noml` 锁定） |
| 单元测试 | 逐文件 `no test`：607 断言 / 0 失败 |
| 运行时差分 | 27 个 fixture，`runtime-diff` 27/27 true（需 `rustc`，不进默认套件） |
| 审核 | `names`：`conditional-pass`，L1/L2/L3-vet/L3-build/c-ratio 全 pass |

## 工作原理

```
  *.rs ──rust2json(syn-serde)──▶ RAST.json ──┐
  （Rust 侧，一次性 / 无语义）                 │
                                             ▼
  ┌─────────────────── norust 包（全部 Nolang 实现）───────────────────┐
  │  ① rast/canon   RAST.json → CANON      校验版本、去糖、arena 化    │
  │  ② lower        CANON → NAST           保守 kind 映射，保留 span   │
  │  ③ emit/rules   NAST → .no 文本         A/B/C 分类、符号与单态化   │
  │  ④ placeholder  不可映射节点 → R2NO-TODO 块 + manifest.noml        │
  │  ⑤ audit        L1~L4 审核 → audit.noml                            │
  └────────────────────────────┬───────────────────────────────────────┘
                               ▼
              out/<crate>.no  +  .manifest.noml  +  .audit.noml
```

三层 IR：**RAST**（syn-serde JSON，外部只读契约）→ **CANON**（自有冻结 schema，屏蔽 syn 版本噪声）→ **NAST**（arena 节点 + 符号决策，承载占位符）。递归结构统一用 arena `[]rnode` + `i64` id，不用 tagged enum（Nolang tagged enum 是栈式定长，无法承载递归）。

**A/B/C 三类覆盖**：A 语法语义直接对应、零占位；B 需降级或模式变换（如 `use` / `const` / `enum` / impl）；C 无法静态对应，落占位符（宏 / 未支持的 trait / 生命周期等）。`audit.noml` 单列 C 类占比，超过阈值（0.35）即 fail。每个占位符带稳定 ID、原因码、`rast-path`、期望类型，供 AI / 人工逐项改写后重跑审核收敛。

## 目录结构

```
.
├── AGENTS.md            # AI agent 指南与 skill 路由
├── Makefile             # make sync-agents / sync-links
├── workspace.noml       # 登记同名包 norust/
├── rust2json/           # Rust 侧 RAST(JSON) 导出器（syn 2 + syn-serde 0.3.2）
├── norust/              # 同名包 = 工具本体
│   ├── main.no          # CLI 分派
│   ├── lib.no           # 裸模块导出（跨模块调用前提）
│   ├── package.noml     # 包清单（锁定编译器 v0.4.60）
│   ├── src/             # 流水线各阶段模块（rast/canon/ir/lower/emit/
│   │                    #   rules/expr/mono/modgraph/placeholder/audit/
│   │                    #   e2e/registry/utils）
│   ├── tests/           # 逐文件断言 + e2e + fixtures（32 个 fixture 目录）
│   └── dist/            # 构建产物 norust（gitignored）
├── out/                 # 转译输出：<crate>.no / .manifest.noml / .audit.noml
├── tmp/                 # e2e / 差分临时目录（gitignored，非事实来源）
├── scripts/             # sync-agents.sh
└── .github/
    ├── actions/setup-nolang/  # 安装自带 LLVM 的 no 编译器
    └── workflows/             # test.yml（自检）/ release.yml（发布）
```

## 快速开始

若尚无 `no` 编译器：

```sh
curl -fsSL https://raw.githubusercontent.com/lizongying/nolang/main/install.sh | sh
```

本工具在 `audit` / `check` 的 L3 门禁里会调用 `no vet` / `no build`。默认编译器路径指向本地开发仓库，可用 `NO_BIN` 覆盖（空串忽略）。构建与运行：

```sh
no build norust                       # 产物：norust/dist/norust
./norust/dist/norust version          # 0.0.29-p28
./norust/dist/norust names            # 转译内置 names crate → out/names.{no,manifest.noml,audit.noml}
```

> CLI 请用编译产物直接执行（`./norust/dist/norust ...`）；`no run --` 传参不可靠。

## CLI 子命令

| 命令 | 作用 |
| --- | --- |
| `names` | 转译内置 `names` crate，生成 `.no` + `manifest.noml` + `audit.noml`，输出 A/B/C 覆盖统计 |
| `audit <crate>` | 对已生成的 `.no` + manifest 重跑 L1~L4，重写 `audit.noml` |
| `check <crate>` | 端到端门禁：真实 `no vet --strict` / `no build` + 审核；非 pass / conditional-pass 退出 1 |
| `diff <fixture>` | Rust 与转译后 Nolang 运行时输出比对（`min-expr` / `min-if` / … / `min-float` 等 27 个） |
| `rast-info <rast.json>` | 解析、校验 schema 版本、统计 RAST 节点；非 `ok` 状态退出 1 |
| `version` | 打印版本 |

非 `ok` 状态一律 `exit(1)`，可直接作为审核门禁使用。crate 名 → fixture 的映射在 `norust/src/registry.no`，接 Cargo / crates.io 时只需扩展注册表。

## 转换能力

**已覆盖**（按阶段演进）：数值函数体、if 表达式、语句级 if / 提前 return、`while`、`for` 范围循环、普通函数调用、mod 图（内联 / 单文件 / 多级树递归）、inherent 方法、trait impl、闭包、迭代器适配器（`map` / `filter` / `fold` / `collect` / `flat_map` / `zip`）、泛型 `<T>` 单态化（单 / 多类型参数、单定义多实例、泛型 struct / `impl<T>` 方法）、表达式类型推断、元组（展开为独立局部变量）、多返回值函数、浮点 IEEE 溢出声明（`#{overflow=inf}`）。

**未覆盖 / 暂缓**：宏展开、`async` / `await`、生命周期标注、`dyn Trait`、HRTB、真 f32 宽度收窄、turbofish、嵌套泛型实参（`Wrapper<Vec<T>>`）、方法返回元组、元组当实参；`bench` 按指示暂缓。这些构造落显式占位符或骨架，不静默丢弃。

## 测试与门禁

```sh
no vet --strict norust         # 0 error
no build norust                # EXIT=0
for f in norust/tests/*.no; do no test "$f"; done   # 逐文件，607 断言 / 0 失败
```

- `no test` 有单文件 60s 硬超时，故 e2e 按 fixture 拆成多个 test 文件逐个跑；包级一次性 `no vet --strict` 偶发被环境资源杀掉（137/143），用逐文件 + `src` 分组 vet 加 build 作等价验证。
- **golden 是独立计算的期望值规范**，不是拷贝工具当前输出；篡改任一 golden 值测试立即失败。生成物经 `no fmt` 规范化后与 `want-out.no` 逐字比对。
- 运行时差分需 `rustc`，不进默认套件；全量 27/27 true。
- 约定：只修工具本体（`norust/src/*.no`、`main.no`、`lib.no`、测试与 fixture），发现问题增强 lower / emit / placeholder / audit 后让工具重跑，**不手改转译产物**。

## 设计文档与约定

- 完整设计与逐阶段实施记录见本地 `.agents/plans/rust2no-design.md`（含实测依据、关键坑与红线，未纳入版本控制）。
- Agent 路由与红线见 [AGENTS.md](AGENTS.md) 与 `.agents/rules/`。
- CLI / 审核契约、NOML 清单格式（全裸键、空值 `nil`）、占位符原因码与 A/B/C 门禁口径，均以方案文档为准。

## 同步 Agent 配置

```sh
make sync-agents                    # 从 nolang 仓库拉取最新 skills/rules 到 .agents/
make sync-links                     # 创建/修复工具目录中的软链接
sh scripts/sync-agents.sh --check   # 只检查软链接，不修改
```

`make sync-agents` 只覆盖远端有的文件，本地独有的 skills/rules 会保留，`.agents/plans/` 与 `.agents/specs/` 不受影响；可用 `make sync-agents NO_LANG_BRANCH=<ref>` 指定分支。详见 [AGENTS.md](AGENTS.md)。

## CI / Release

- **push / PR**：`.github/workflows/test.yml` 用 setup-nolang 安装编译器，构建 `dist/norust`、打包 AST，运行 CLI 与全部测试；e2e 内部 shell 通过 `NO_BIN` 指向本步实际安装的编译器。制品上传可执行文件 + `norust-ast.zip`。
- **推送 `v*` tag**：`.github/workflows/release.yml` 交叉编译多平台二进制、打包 AST、生成 checksums 并发布 GitHub Release；也可在 Actions 页手动触发给已有 Release 补发资产。

## License

Apache-2.0
