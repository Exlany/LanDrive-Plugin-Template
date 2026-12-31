# LanDrive 插件仓库模板

[English](README.md) | 简体中文

用于创建你自己 LanDrive 插件仓库的官方开源模板，内置 **6 个按权限由低到高分层的 Rust 入门示例**，方便按需挑选最小起点。一个 Git 仓库可以维护多个插件，每个插件放在独立目录中，包含各自的清单（`landrive.plugin.json`）、源码、JSON Schema、静态 SVG 图标、许可证与构建说明。

## 快速上手

### 1. 基于模板创建仓库

点击 GitHub 页面上的 **Use this template**（或直接克隆本仓库），创建你自己的插件仓库。

### 2. 运行只读结构检查

在仓库根目录执行离线检查（需要 Node.js ≥ 24.15、pnpm ≥ 12）：

```sh
pnpm install --frozen-lockfile --ignore-scripts
pnpm check
```

这一步会校验仓库索引（`landrive.repository.json`）、各插件清单、JSON Schema、静态 SVG 图标、必备文档以及 `sdk-source.json` 锁定信息，不会编译也不会运行任何插件代码。

### 3. 按文档配置开发与构建

按[开发与验证指南](docs/development.md)准备 Rust 工具链、运行原生测试并构建 Wasm Component。

> [!NOTE]
> **关于 `LANDRIVE_SDK_SOURCE`（SDK 源码预览说明）**：LanDrive 插件 SDK 与 DevKit 目前处于源码预览阶段，尚未发布到 crates.io。待主仓库（`Exlany/LanDrive`）正式开源并发布包后，即可直接一键拉取依赖；现阶段请按 [`sdk-source.json`](sdk-source.json) 锁定的版本检出源码，并将环境变量 `LANDRIVE_SDK_SOURCE` 指向该目录进行开发。

如果你使用 AI 编程助手（Codex、Claude Code、Cursor 等），还可以顺手安装同版 `landrive-plugin-sdk` Skill，详见 [Skill 安装指南](docs/agent-skills.md)。

## 入门示例

按你的插件实际需要，优先选择权限最小的示例作为起点：

| 示例插件 | 适合做什么 | Wasm 能力分类 |
| --- | --- | --- |
| [title-normalizer](plugins/title-normalizer/README.md) | 纯文本计算，不接触文件或外部服务，是最轻量的入门与测试模板 | `processor`（`pure`） |
| [text-tools](plugins/text-tools/README.md) | 单插件提供多项文本功能，带类型化配置项和声明式设置表单 | `processor`（`pure`） |
| [stream-copy](plugins/stream-copy/README.md) | 按块读取受限输入文件流，并生成一份新的派生输出 | `managed-processor`（`derive`） |
| [stream-inspect](plugins/stream-inspect/README.md) | 只读扫描受限输入流（如统计字节长度、计算 BLAKE3-256 摘要），不生成输出文件 | `managed-observation`（`observe`） |
| [shared-service](plugins/shared-service/README.md) | 调用 LanDrive 提供的共享 AI 任务接口，支持离线模拟数据自测 | `managed-processor` + `shared-ai` |
| [persistence-reference](plugins/persistence-reference/README.md) | 读写插件私有缓存与记录、做受限分页查询，并安全处理未知执行结果 | `managed-persistence` |

<details>
<summary>实验性示例（未编入 <code>landrive.repository.json</code> 索引）</summary>

[`examples/`](examples/) 目录下保留了三个实验性参考示例，未加入仓库索引，也不作为正式插件使用：

- [`examples/managed-native`](examples/managed-native/README.md)：本地原生 UTF-8 字节统计示例（含 Linux/Windows x86_64 合成夹具）。可直接编译运行本地处理器，或执行 `pnpm test` 核对清单与合成发布字段，开发阶段无需购买证书或手工签名。
- [`examples/gpui-view-demo`](examples/gpui-view-demo/README.md)：GPUI 沙箱视图实验示例（`landrive:ui/gpui-view@0.1.0`），区别于标准 v1 插件的声明式设置界面（`settings-help` / `settings-form`）。
- [`examples/mcp-client-demo`](examples/mcp-client-demo/README.md)：面向 LanDrive Server Open API 与 MCP v1 端点（`POST /mcp`）的独立 Node.js 客户端脚本，属于外部客户端而非 Wasm 插件。

</details>

## 改造与上架到社区目录

1. **修改仓库索引**：编辑根目录 [`landrive.repository.json`](landrive.repository.json) 中的 `repository_id`、名称、描述和分组；删掉不需要的示例并移除对应条目，将你的插件放在 `plugins/<名称>/`（也可按类别分层，如 `plugins/media/artwork/`）。
2. **替换占位命名空间与许可协议**：将示例中的 `org.example.*`（`plugin_id`、`publisher_id` 与能力 ID）全部替换为你的反向域名标识，按需把根目录及插件目录中的 `LICENSE` 版权人或开源/商业协议替换为你自己的选择（本模板采用 MIT 许可，方便直接二次改造），并确保每个插件都备齐 `landrive.plugin.json`、`README.md`、`BUILD.md`、`LICENSE`、静态 SVG 图标、JSON Schema 与 `Cargo.lock`。
3. **本地校验并更新版本号**：提交前确认 `pnpm check` 通过（具备 SDK 环境时一并运行 `cargo test --locked` 与 `landrive-devkit repository check .`）。每次修改已发布插件都必须提升 `landrive.plugin.json` 的 `version`。
4. **添加 topic 并打标签自动收录**：将你的插件仓库设为公开（Public），添加 GitHub topic **`landrive-plugin`**，然后推送形如 **`v1.0.0`**（`vX.Y.Z`）的版本标签，已公开的 [`Exlany/LanDrive-Community-Plugins`](https://github.com/Exlany/LanDrive-Community-Plugins) 会自动校验并收录。

## 开发边界与约定

- **不可变提交读取**：LanDrive 读取远端仓库时，会先锁定到同一个不可变 Git commit，再读取索引与插件文件。
- **发现 ≠ 信任或授权**：仓库索引只负责源码发现；验签、安装与用户授权由 LanDrive 主程序独立把关。
- **只提交源码与文档**：不要提交 `.wasm`、`.ldplugin`、`.crate`、`target/` 等构建产物，更不要提交凭据、签名私钥或用户数据。
- **声明式界面与安全重试**：标准 v1 插件通过 `landrive.plugin.json` 声明闭集设置界面（`settings-help` / `settings-form`），不嵌入自定义 HTML/JS；持久化操作若结果未知，必须保留原 `operation_id` 查询状态，绝不换 ID 自动重发。

## 生态仓库与延伸文档

**LanDrive 插件生态**

- `Exlany/LanDrive`（主项目、插件 SDK 与 DevKit，即将开源）
- `Exlany/LanDrive-Plugins`（官方第一方插件仓库，即将开源）
- [`Exlany/LanDrive-Community-Plugins`](https://github.com/Exlany/LanDrive-Community-Plugins)（已公开的社区插件聚合目录）
- [`Exlany/LanDrive-Plugin-Indexers`](https://github.com/Exlany/LanDrive-Plugin-Indexers)（已公开的插件索引器仓库）

**延伸文档**

- [开发与验证](docs/development.md) · [Skill 安装](docs/agent-skills.md) · [仓库结构](docs/repository-layout.md) · [发布指南](docs/publishing.md) · [故障排查](docs/troubleshooting.md)
- [CONTRIBUTING.md](CONTRIBUTING.md) · [SECURITY.md](SECURITY.md) · [CHANGELOG.md](CHANGELOG.md) · [AGENTS.md](AGENTS.md)
