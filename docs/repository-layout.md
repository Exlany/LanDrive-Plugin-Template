# 仓库结构与索引规范

根目录的 `landrive.repository.json` 是 LanDrive 发现本仓库插件的唯一索引。每个条目只登记 `plugin_id`、相对目录 `path` 和 `groups`；名称、版本、静态 SVG 图标、权限、配置 schema 与声明式 UI 贡献统一维护在插件自己的 `landrive.plugin.json` 中。

```text
landrive.repository.json
sdk-source.json
plugins/<slug>/
  landrive.plugin.json
  README.md
  BUILD.md
  LICENSE
  assets/icon.svg
  schemas/
  src/
```

可按类别分层组织（如 `plugins/media/artwork/`）。每个插件目录都须提供自己的 `README.md`、`BUILD.md` 与 `LICENSE`，且索引中的 `plugin_id` 必须与插件清单完全一致。

## 索引与安全约束

- **索引格式**：`repository_version` 固定为 `1`，所有字段必填，禁止未知字段与重复键；根 JSON 上限 128 KiB。
- **数量与唯一性**：至少 1 个、最多 128 个插件；最多 32 个分组；插件 ID、目录路径与分组 ID 不可重复，插件引用的分组必须存在。
- **路径规则**：必须为仓库内相对目录，≤ 240 字节、≤ 16 段；禁止绝对路径、空段、`.`、`..`、反斜线与 URL。
- **对象与图标安全**：读取方须检查 Git 树对象，拒绝符号链接、特殊文件和跨仓库引用；SVG 图标须符合静态 profile，禁止脚本与外部引用。
- **不可变提交读取**：读取远端仓库时先解析为不可变 Git commit，再从同一个 commit 读取索引与插件文件。仓库发现仅用于展示，签名验签、安装和用户授权由 LanDrive 独立处理。

完整格式规范见同版 `Exlany/LanDrive`（主项目，即将开源）源码中的 `docs/developer-guide/plugins` 目录。
