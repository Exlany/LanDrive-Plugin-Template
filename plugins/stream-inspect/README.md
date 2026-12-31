# 只读流检查

这个示例按块读取已知长度不超过 1 MiB 的输入，返回长度和 BLAKE3-256 摘要，不创建候选。

清单、权限、配置和 schema 位于本目录的 `landrive.plugin.json` 和 `schemas/`。构建前请按[开发指南](../../docs/development.md)准备与根目录 `sdk-source.json` 一致的 SDK 和工具，并阅读 [BUILD.md](BUILD.md)。

从模板仓库根目录运行：

```sh
cargo test --locked --manifest-path plugins/stream-inspect/Cargo.toml
"$LANDRIVE_SDK_SOURCE/target/release/landrive-devkit" build plugins/stream-inspect --locked
"$LANDRIVE_SDK_SOURCE/target/release/landrive-devkit" check plugins/stream-inspect --abi --runner "$LANDRIVE_SDK_SOURCE/target/release/landrive-plugin-runner"
"$LANDRIVE_SDK_SOURCE/target/release/landrive-devkit" test plugins/stream-inspect --cases plugins/stream-inspect/cases.json --runner "$LANDRIVE_SDK_SOURCE/target/release/landrive-plugin-runner"
```

示例使用合成数据。读取结束不代表真实来源已经结清或重新授权。
