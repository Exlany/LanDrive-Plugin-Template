# 构建说明

构建使用根目录 `sdk-source.json` 指定的 SDK revision 和本目录的 `Cargo.lock`。请按[开发指南](../../docs/development.md)准备同一版本的 DevKit、runner、Rust 工具链、`wasm32-unknown-unknown` target 和锁定依赖。

在模板仓库根目录执行：

```sh
cargo test --locked --manifest-path plugins/persistence-reference/Cargo.toml
"$LANDRIVE_SDK_SOURCE/target/release/landrive-devkit" build plugins/persistence-reference --locked
"$LANDRIVE_SDK_SOURCE/target/release/landrive-devkit" check plugins/persistence-reference --abi --runner "$LANDRIVE_SDK_SOURCE/target/release/landrive-plugin-runner"
```
