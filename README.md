# norust

由 [nobootstrap](https://github.com/lizongying/nobootstrap) 生成的 Nolang 工作区。

## 结构

```
norust/
├── AGENTS.md          # AI agent 指南
├── Makefile           # make sync-agents / sync-links
├── workspace.noml     # 登记同名包
├── .agents/           # rules / skills / plans / specs（唯一权威）
├── .github/
│   ├── actions/setup-nolang/  # 安装自带 LLVM 的 no 编译器
│   └── workflows/             # test.yml（自检）/ release.yml（发布）
├── scripts/
│   └── sync-agents.sh # 同步 .agents 到各工具目录
└── norust/   # 同名包
    ├── main.no
    ├── lib.no
    ├── package.noml
    ├── src/utils.no
    └── tests/test.no
```

## 快速开始

```sh
no run norust
# 输出: Hello, norust
```

生成的 `package.noml` 默认 `compiler.version: 'latest'`，与 CI 的 `setup-nolang` 默认版本一致。

若尚无 `no` 编译器：

```sh
curl -fsSL https://raw.githubusercontent.com/lizongying/nolang/main/install.sh | sh
```

## 同步 Agent 配置

```sh
make sync-agents                 # 从 nolang 仓库拉取最新 skills/rules 到 .agents/
make sync-links                  # 创建/修复工具目录中的软链接
sh scripts/sync-agents.sh --check # 只检查软链接，不修改
```

`make sync-agents` 只覆盖远端有的文件，本地独有的 skills/rules 会保留，`.agents/plans/`
与 `.agents/specs/` 不受影响；可用 `make sync-agents NO_LANG_BRANCH=<ref>` 指定分支。
更新 `.agents/` 内容后运行 `make sync-links` 刷新软链接；详见 `AGENTS.md`。

## CI / Release

- push 或 PR：`.github/workflows/test.yml` 用 setup-nolang 安装 `no`，编译并运行 `norust`，再跑 `no test norust/tests`；可执行文件与 `norust-ast.zip` 上传为 CI 制品。
- 推送 `v*` tag：`.github/workflows/release.yml` 交叉编译多平台二进制并打包 `norust-ast.zip`，上传 CI 制品、生成 checksums 并发布 GitHub Release。
- 也可在 Actions 页手动触发 Release 并指定 tag，给已有 Release 补发资产。
