# 类型化配置与多能力

这个示例在一个插件中提供 normalize 和 uppercase 两项能力。`collapse_whitespace` 是每次调用的普通配置，默认配置为 `{}`；配置和结果不会保存用户设置或修改文件。

清单、权限、配置和 schema 位于本目录的 `landrive.plugin.json` 和 `schemas/`。构建前请按[开发指南](../../docs/development.md)准备与根目录 `sdk-source.json` 一致的 SDK 和工具，并阅读 [BUILD.md](BUILD.md)。

从模板仓库根目录运行：

```sh
cargo test --locked --manifest-path plugins/text-tools/Cargo.toml
"$LANDRIVE_SDK_SOURCE/target/release/landrive-devkit" build plugins/text-tools --locked
"$LANDRIVE_SDK_SOURCE/target/release/landrive-devkit" check plugins/text-tools --abi --runner "$LANDRIVE_SDK_SOURCE/target/release/landrive-plugin-runner"
"$LANDRIVE_SDK_SOURCE/target/release/landrive-devkit" test plugins/text-tools --cases plugins/text-tools/cases.json --runner "$LANDRIVE_SDK_SOURCE/target/release/landrive-plugin-runner"
```
