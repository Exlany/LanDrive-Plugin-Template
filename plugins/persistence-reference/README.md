# 持久化参考

这个示例使用内存中的模拟数据，演示可重建的缓存、记录和查询。操作结果未知时，保留原 operation ID 并查询该操作，不自动生成新命令重发。

清单、权限、配置和 schema 位于本目录的 `landrive.plugin.json` 和 `schemas/`。构建前请按[开发指南](../../docs/development.md)准备与根目录 `sdk-source.json` 一致的 SDK 和工具，并阅读 [BUILD.md](BUILD.md)。

从模板仓库根目录运行：

```sh
cargo test --locked --manifest-path plugins/persistence-reference/Cargo.toml
"$LANDRIVE_SDK_SOURCE/target/release/landrive-devkit" build plugins/persistence-reference --locked
"$LANDRIVE_SDK_SOURCE/target/release/landrive-devkit" check plugins/persistence-reference --abi --runner "$LANDRIVE_SDK_SOURCE/target/release/landrive-plugin-runner"
"$LANDRIVE_SDK_SOURCE/target/release/landrive-devkit" test plugins/persistence-reference --cases plugins/persistence-reference/cases.json --persistence-fixture plugins/persistence-reference/fixtures/persistence.json --runner "$LANDRIVE_SDK_SOURCE/target/release/landrive-plugin-runner"
```

真实数据的权限和提交证据由 LanDrive 管理。
