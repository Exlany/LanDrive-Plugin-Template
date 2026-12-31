# 受管流复制

这个示例按块读取分配的输入，生成封存候选；`chunk_bytes` 的范围为 1–65536。

清单、权限、配置和 schema 位于本目录的 `landrive.plugin.json` 和 `schemas/`。构建前请按[开发指南](../../docs/development.md)准备与根目录 `sdk-source.json` 一致的 SDK 和工具，并阅读 [BUILD.md](BUILD.md)。

从模板仓库根目录运行：

```sh
cargo test --locked --manifest-path plugins/stream-copy/Cargo.toml
"$LANDRIVE_SDK_SOURCE/target/release/landrive-devkit" build plugins/stream-copy --locked
"$LANDRIVE_SDK_SOURCE/target/release/landrive-devkit" check plugins/stream-copy --abi --runner "$LANDRIVE_SDK_SOURCE/target/release/landrive-plugin-runner"
"$LANDRIVE_SDK_SOURCE/target/release/landrive-devkit" test plugins/stream-copy --cases plugins/stream-copy/cases.json --runner "$LANDRIVE_SDK_SOURCE/target/release/landrive-plugin-runner"
```

示例使用合成数据。封存不等于发布；真实输入的授权、资源限制和候选发布由 LanDrive 管理。
