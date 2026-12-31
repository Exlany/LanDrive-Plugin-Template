# Agent Guidelines

Before developing or modifying plugins in this repository, install the `landrive-plugin-sdk` skill per [`docs/agent-skills.md`](docs/agent-skills.md), then read [`sdk-source.json`](sdk-source.json), [`landrive.repository.json`](landrive.repository.json), and the target plugin's `README.md`, `BUILD.md`, and `landrive.plugin.json`.

- **Scope**: Confirm target directories from `landrive.repository.json`, modify only the plugins relevant to the task, and preserve existing user changes.
- **Version & Single Source of Truth**: Keep the SDK, DevKit, and runner on the exact same commit. Plugin names, static SVG icons, permissions, config schemas, and declarative UI (with LanDrive Desktop (GPUI) as the primary desktop client) are defined solely in each plugin's `landrive.plugin.json`.
- **Unknown-Outcome Discipline**: When an operation outcome is unknown, preserve the original `operation_id` and query the original operation status—never generate a new ID to auto-retry.
- **Layered Verification**: After completing edits, run the required checks (`pnpm` for JavaScript checks, `cargo` for Rust) and report source checks, native tests, component ABI checks, and actual runtime execution results separately.
- **Commit Boundaries**: Commit source code and documentation only. Never commit credentials, user data, `.wasm`/`.ldplugin`/`.crate` build artifacts, or raw private logs.
