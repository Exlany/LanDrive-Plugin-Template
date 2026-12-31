# 共享服务示例

这个示例通过共享 AI 任务接口使用合成测试数据，演示服务调用。它不会配置真实服务、加载模型或读取凭据；状态为 pending 或 unknown 时会保留原操作引用。

清单、权限、配置和 schema 位于本目录的 `landrive.plugin.json` 和 `schemas/`。构建前请按[开发指南](../../docs/development.md)准备与根目录 `sdk-source.json` 一致的 SDK 和工具，并阅读 [BUILD.md](BUILD.md)。

从模板仓库根目录运行：

```sh
cargo test --locked --manifest-path plugins/shared-service/Cargo.toml
"$LANDRIVE_SDK_SOURCE/target/release/landrive-devkit" build plugins/shared-service --locked
"$LANDRIVE_SDK_SOURCE/target/release/landrive-devkit" check plugins/shared-service --abi --runner "$LANDRIVE_SDK_SOURCE/target/release/landrive-plugin-runner"
"$LANDRIVE_SDK_SOURCE/target/release/landrive-devkit" test plugins/shared-service --cases plugins/shared-service/cases.json --ai-fixture plugins/shared-service/fixtures/ai.json --runner "$LANDRIVE_SDK_SOURCE/target/release/landrive-plugin-runner"
```

合成测试数据不代表真实服务；真实配置、授权和执行由 LanDrive 管理。
