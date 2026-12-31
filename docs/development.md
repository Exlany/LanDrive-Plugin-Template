# 开发与验证指南

开始前，先在本仓库根目录跑通[快速上手](../README.zh-CN.md#快速上手)中的只读检查（`pnpm check`），再按需求挑选示例插件。搭配 AI Agent 开发时，建议先按 [Skill 安装指南](agent-skills.md)安装项目级指引。

## 1. 准备 SDK 与开发工具

1. 当前 LanDrive SDK 仍处于源码预览阶段（待 `Exlany/LanDrive` 正式开源并发布包后可直接拉取）。现阶段请查看根目录 [`sdk-source.json`](../sdk-source.json) 锁定的 commit，检出对应版本的源码，并将 `LANDRIVE_SDK_SOURCE` 设为该目录的绝对路径。
2. 安装 SDK 要求的 Rust 工具链与 `wasm32-unknown-unknown` target（以 SDK 根目录 `rust-toolchain.toml` 为准）。
3. 在 SDK 根目录构建同版 `landrive-devkit` 与 `landrive-plugin-runner`（以下以 Linux Shell 为例）：

```sh
cd "$LANDRIVE_SDK_SOURCE"
scripts/run-linux-resource-bounded.sh -- cargo build --locked --release -p landrive-devkit -p landrive-plugin-runner
```

> [!WARNING]
> Cargo 构建会执行构建脚本（`build.rs`）和过程宏，请只对你信任的源码与依赖执行构建。SDK、DevKit 与 runner 必须来自同一个 commit；升级 SDK 时请将 `sdk-source.json`、依赖锁文件与 Skill 一并审查。

## 2. 验证单个插件（以 `title-normalizer` 为例）

回到本仓库根目录执行完整验证闭环：

```sh
cargo test --locked --manifest-path plugins/title-normalizer/Cargo.toml
"$LANDRIVE_SDK_SOURCE/target/release/landrive-devkit" repository check .
"$LANDRIVE_SDK_SOURCE/target/release/landrive-devkit" build plugins/title-normalizer --locked
"$LANDRIVE_SDK_SOURCE/target/release/landrive-devkit" check plugins/title-normalizer --abi \
  --runner "$LANDRIVE_SDK_SOURCE/target/release/landrive-plugin-runner"
"$LANDRIVE_SDK_SOURCE/target/release/landrive-devkit" test plugins/title-normalizer \
  --cases plugins/title-normalizer/cases.json \
  --runner "$LANDRIVE_SDK_SOURCE/target/release/landrive-plugin-runner"
```

### 每一步验证什么

| 步骤 | 命令 | 验证范围 |
| --- | --- | --- |
| 1 | `cargo test --locked` | 原生 Rust 处理器与 TestKit 契约测试 |
| 2 | `landrive-devkit repository check .` | 索引、清单、schema、SVG 图标与文档（不构建组件） |
| 3 | `landrive-devkit build ... --locked` | 使用锁定依赖构建 Wasm Component |
| 4 | `landrive-devkit check ... --abi` | 静态校验组件 imports/exports 与 WIT 签名（不执行代码） |
| 5 | `landrive-devkit test ... --cases ...` | 在独立开发 runner 中执行合成用例 |

## 3. 边界说明

- **验证分层**：运行 Wasm 组件需要平台支持对应隔离机制；原生测试通过不等于组件已运行，也不等于插件已获准安装或访问用户数据。提交说明请分别列出已运行与未验证项。
- **合成夹具**：共享 AI（`shared-service`）与持久化（`persistence-reference`）示例需传额外 `--ai-fixture` 或 `--persistence-fixture`（详见各插件 `README.md`）。它们仅验证调用契约，真实服务配置、授权与数据提交由 LanDrive 主程序统一管理。
- **构建产物留在本机**：`.wasm`、`.ldplugin` 与 `target/` 不提交到 Git。
