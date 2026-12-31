# 给 AI Agent 安装插件开发 Skill

`landrive-plugin-sdk` 为 AI Agent 提供完整的 LanDrive 插件开发步骤：选择示例、核对同版 SDK 接口、编写处理器并完成分层验证。Skill 随 SDK 源码维护，与工程使用同一版本即可。

## 1. 从固定版本的 SDK 安装

先按[开发指南](development.md#1-准备-sdk-与开发工具)检出 `sdk-source.json` 指定 commit 的源码，并将 `LANDRIVE_SDK_SOURCE` 设为其绝对路径（从本地源码安装无需重复克隆）。

在你的插件项目根目录执行以下任一命令（使用锁定版本的 `skills` CLI，仅写入当前项目目录，不修改全局配置）：

**Bash / Zsh（Linux / macOS）：**

```sh
export LANDRIVE_SDK_SOURCE="/path/to/LanDrive"
DISABLE_TELEMETRY=1 pnpm dlx skills@1.7.4 add "$LANDRIVE_SDK_SOURCE" \
  --skill landrive-plugin-sdk --agent codex --copy
```

**PowerShell（Windows）：**

```powershell
$env:LANDRIVE_SDK_SOURCE = "C:\path\to\LanDrive"
$env:DISABLE_TELEMETRY = "1"
pnpm dlx skills@1.7.4 add "$env:LANDRIVE_SDK_SOURCE" --skill landrive-plugin-sdk --agent codex --copy
```

> 使用 Claude Code、Cursor 或其他 AI Agent 时，将 `--agent codex` 替换为安装器支持的对应名称（可用 `pnpm dlx skills@1.7.4 --help` 查看）。若项目中已有同名自定义 Skill，请先保留原件并对比差异后再更新。

## 2. 确认安装结果

安装后项目中应包含以下目录结构：

```text
.agents/skills/landrive-plugin-sdk/
  SKILL.md
  references/
```

也可运行以下命令确认 Codex 已识别该 Skill：

```sh
DISABLE_TELEMETRY=1 pnpm dlx skills@1.7.4 list --agent codex
```

## 3. 让 Agent 开始开发

在支持命名调用的 Agent 中使用 `$landrive-plugin-sdk`，或直接说明使用 LanDrive 插件开发 Skill，并明确 SDK 路径与目标目录：

```text
使用 $landrive-plugin-sdk，在 plugins/my-plugin 中开发一个标题整理插件。
SDK 源码位于 /path/to/LanDrive，版本以 sdk-source.json 为准。
先阅读 AGENTS.md，并以 title-normalizer 示例为起点。
```

*(提示：Skill 仅提供开发指引；构建与运行仍依赖 SDK 工具链，安装与用户数据访问仍由 LanDrive 独立授权。)*

## 4. 手动安装与升级

- **手动复制**：将 `$LANDRIVE_SDK_SOURCE/skills/landrive-plugin-sdk` 整个目录复制到项目的 `.agents/skills/landrive-plugin-sdk`（保留 `references/`）；其他 Agent 复制到各自约定的项目 Skill 目录。
- **同步升级**：升级 SDK 时，请将 `sdk-source.json`、`Cargo.lock` 与 Skill 一并更新并审查，避免指引与实际 SDK 接口漂移。
