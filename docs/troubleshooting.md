# 故障排查

## 无法获取 LanDrive SDK

- 检查 GitHub 访问权限以及 [`sdk-source.json`](../sdk-source.json) 指定的 commit。
- SDK 目前为源码开发预览，请确认 `sdk-source.json` 指定 commit 仍可从 LanDrive 仓库获取；不要把 Token 写入仓库 URL、文件或日志。

## `pnpm check` 或 `repository check` 失败

- 按错误提示依次检查：`landrive.repository.json` 的版本、ID、路径与分组引用 → 各插件 `landrive.plugin.json` 中的 `plugin_id` 与 schema → 静态 SVG 图标及 `README.md` / `BUILD.md` / `LICENSE` 是否齐全。
- 确认引用路径中不包含符号链接、特殊文件或越界路径。

## 构建缺少工具链、target 或依赖

- 按 SDK 根目录 `rust-toolchain.toml` 安装对应 Rust 版本，并执行 `rustup target add wasm32-unknown-unknown`。
- 保持 `--locked` 构建；如需升级依赖，请将依赖变更与 `Cargo.lock` 一并审查，不要通过删锁文件绕过冲突。

## 组件 ABI 检查或运行失败

- 确认组件已用当前源码重新构建，且 `landrive-devkit` 与 `landrive-plugin-runner` 来自同一个 SDK commit。
- 确认当前操作系统支持所需的沙箱隔离机制；分别记录原生测试、静态 ABI 检查与组件运行的结果，以便快速定位问题层次。

## 持久化操作结果未知

- 保留原 `operation_id` 与完整命令，通过 LanDrive 提供的状态查询/恢复接口确认结果，绝不生成新 ID 自动重发。

## AI Agent 未识别 `landrive-plugin-sdk` Skill

- 按 [Skill 安装指南](agent-skills.md)核对目标 Agent、安装目录与 SDK commit。
- 手动复制时确认保留了完整的 `references/` 目录；已有自定义 Skill 时先比较差异再更新。
