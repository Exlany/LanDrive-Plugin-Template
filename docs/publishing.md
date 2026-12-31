# 本地调试与正式发布

## 先选运行时和能力

六个 Wasm 示例按[开发指南](development.md)使用固定版本的 SDK、DevKit 和 runner。受管原生示例按 [BUILD.md](../examples/managed-native/BUILD.md) 直接运行本地处理器。两种方式都可以用合成数据调试，无须购买证书、逐包手工签名或先发布 GitHub 版本。本地执行不会获得正式安装资格。

插件来源、运行时、提供的能力和用户入口分别判断。同一插件可设计为独立使用、只供其他模块调用或兼具两者。多个模块复用同一个插件身份、安装记录和升级版本，按调用方与能力分别授权。安装一次不等于授权所有调用方。现有原生 v1 清单至少要求一项只读能力，纯入口设计不能虚构 observe 能力。示例只演示真实的文本字节计数，不声明入口或模拟授权。

## GitHub 源码发现

- 官方索引位于 `Exlany/LanDrive-Plugins`（官方第一方插件仓库，即将开源）的 `landrive.repository.json`。核对 `plugin_id`、`path`、`groups`，插件信息和权限仍由各自清单声明。
- 社区仓库使用公开 GitHub 仓库、landrive-plugin topic 和 vX.Y.Z 标签。[聚合脚本](https://github.com/Exlany/LanDrive-Community-Plugins/blob/main/scripts/catalog.mjs)选取最高匹配标签，解析为不可变 commit，再读取同一提交的文件。插件版本取自清单。当前扫描器要求 Wasm 字段，原生示例不加入索引。
- 在 landrive-catalog.json 中按插件 ID 和 releases[].version 选定版本，核对 publisher_id、ref、commit 和 content_hash。历史版本使用该条 release 的提交。用 plugin_id@version 查询 releases.lock.json，逐项比对 source.repositoryId 与 repoId、commit 与 commit、content_hash 与 contentHash。更改已锁定版本的提交或内容会被拒绝。发布新内容时提升版本。
- content_hash 是聚合器按顺序对插件目录各文件的路径、字节长度和内容（各段以 NUL 结束）计算的 SHA-256。它不能用于验证下载包。目录登记也不授予信任。

## 正式准入与合成示例的边界

当前社区目录的自动化扫描与 `Exlany/LanDrive`（主项目，即将开源）中 `landrive-devkit` 的目录提案以 Wasm（`wasm-component` / `wasm32`）为主，未接纳的提案不能用于正式安装。

原生示例的 `pnpm test` 只在本地比较合成字段。它不访问 GitHub、不验证真实仓库或标签来源，也不下载、验签或安装发布包。

- **源码记录**。测试比对模拟的仓库 ID、标签、commit 和源码锁。目录的 `content_hash` 不能证明某个二进制由该源码构建。
- **整包摘要**。测试按 `plugins/{publisher_id}/{plugin_id}/{version}.ldplugin` 查找模拟的 `TargetDescription`，比对版本、平台、架构、整包长度和 SHA-256，以及模拟的 GitHub 资产摘要。`linux`、`windows` 和 `x86_64` 仅是从样例清单 `runtime.targets` 选取的合成目标值，不代表正式目录支持这些平台。
- **包内程序**。每个 `entry` 的 `byte_length` 和 `sha256` 只描述该条目的合成字节，与整包摘要分开检查。

正式准入仍须核验已接纳的签名元数据、发布者命名空间绑定和 Ed25519 包签名。模板不要求开发者购买商业证书或逐包手工签名，也不提供代签服务。安装、沙箱与用户授权由 LanDrive 主程序处理。

## 提交边界

发布前审查权限、配置 schema、commercial 策略、静态 SVG、LICENSE 和适用的 Cargo.lock。记录 SDK commit、已执行检查与未验证平台。模板仓只提交源码和文档，禁止提交或通过 Release、Actions 附件分发构建产物，禁止提交凭据、私钥或用户数据。
