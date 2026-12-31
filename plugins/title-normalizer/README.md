# 标题整理

这个示例整理合成标题并返回候选文本，不联网，也不修改文件。输入只有 `title`，配置为 `{}`；空标题和超限分别返回声明的领域错误。

清单、权限、配置和 schema 位于本目录的 `landrive.plugin.json` 和 `schemas/`。构建前请按[开发指南](../../docs/development.md)准备与根目录 `sdk-source.json` 一致的 SDK 和工具，并阅读 [BUILD.md](BUILD.md)。

从模板仓库根目录运行：

```sh
cargo test --locked --manifest-path plugins/title-normalizer/Cargo.toml
"$LANDRIVE_SDK_SOURCE/target/release/landrive-devkit" build plugins/title-normalizer --locked
"$LANDRIVE_SDK_SOURCE/target/release/landrive-devkit" check plugins/title-normalizer --abi --runner "$LANDRIVE_SDK_SOURCE/target/release/landrive-plugin-runner"
"$LANDRIVE_SDK_SOURCE/target/release/landrive-devkit" test plugins/title-normalizer --cases plugins/title-normalizer/cases.json --runner "$LANDRIVE_SDK_SOURCE/target/release/landrive-plugin-runner"
```
