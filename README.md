# LanDrive Plugin Repository Template

English | [简体中文](README.zh-CN.md)

Official open-source template for creating your own LanDrive plugin repository. It includes **6 Rust starter examples** layered from lowest to highest privilege, so you can pick the smallest starting point for your use case. A single Git repository can maintain multiple plugins, each in its own directory with an independent manifest (`landrive.plugin.json`), source code, JSON Schemas, static SVG icon, license, and build guide.

## Quick Start

### 1. Create your repository

Click **Use this template** on GitHub (or clone this repository) to create your own plugin repository.

### 2. Run the read-only structure check

From the repository root, run the offline conformance check (requires Node.js ≥ 24.15 and pnpm ≥ 12):

```sh
pnpm install --frozen-lockfile --ignore-scripts
pnpm check
```

This validates `landrive.repository.json`, every plugin manifest, JSON Schemas, static SVG icons, required docs, and `sdk-source.json` pins—without compiling or running any plugin code.

### 3. Set up SDK development and builds

Follow the [Development & Verification Guide](docs/development.md) to configure your Rust toolchain, run native tests, and build Wasm Components.

> [!NOTE]
> **About `LANDRIVE_SDK_SOURCE` (SDK source preview)**: The LanDrive Plugin SDK and DevKit are currently in a source preview stage and have not yet been published to crates.io. Once the main repository (`Exlany/LanDrive`) is open-sourced and packages are published, you will be able to pull the SDK directly with a single command. For now, develop against the exact SDK commit pinned in [`sdk-source.json`](sdk-source.json) and point `LANDRIVE_SDK_SOURCE` to that local checkout.

If you develop with an AI coding agent (Codex, Claude Code, Cursor, etc.), you can also install the matching `landrive-plugin-sdk` skill—see the [Agent Skills Guide](docs/agent-skills.md).

## Starter Examples

Pick the example with the smallest permission footprint that fits what your plugin needs to do:

| Example | Good For | Wasm Capability World |
| --- | --- | --- |
| [title-normalizer](plugins/title-normalizer/README.md) | Pure text processing with no file or service access—the simplest starting point and contract test template | `processor` (`pure`) |
| [text-tools](plugins/text-tools/README.md) | Bundling multiple actions in one plugin with typed settings and a declarative settings form | `processor` (`pure`) |
| [stream-copy](plugins/stream-copy/README.md) | Reading a scoped input file stream in chunks and producing a new derived output | `managed-processor` (`derive`) |
| [stream-inspect](plugins/stream-inspect/README.md) | Read-only inspection of a scoped input stream (e.g. byte length and BLAKE3-256 hash) without creating output files | `managed-observation` (`observe`) |
| [shared-service](plugins/shared-service/README.md) | Calling LanDrive's shared AI task interface, verified offline with mock fixtures | `managed-processor` + `shared-ai` |
| [persistence-reference](plugins/persistence-reference/README.md) | Saving plugin-private cache or records, running bounded queries, and handling unknown operation outcomes safely | `managed-persistence` |

<details>
<summary>Experimental Examples (Not Indexed in <code>landrive.repository.json</code>)</summary>

The [`examples/`](examples/) directory includes three experimental reference demos excluded from the repository index and not intended as production plugins:

- [`examples/managed-native`](examples/managed-native/README.md): Local native UTF-8 byte counter demo using synthetic Linux/Windows x86_64 fixtures. Run the local handler directly or use `pnpm test` to verify manifest and synthetic release checks (no certificate purchase or manual signing required).
- [`examples/gpui-view-demo`](examples/gpui-view-demo/README.md): Experimental sandboxed GPUI view demo (`landrive:ui/gpui-view@0.1.0`), separate from standard v1 declarative settings (`settings-help` / `settings-form`).
- [`examples/mcp-client-demo`](examples/mcp-client-demo/README.md): Standalone Node.js client script for LanDrive Server's Open API & MCP v1 endpoint (`POST /mcp`)—an external client, not a Wasm plugin.

</details>

## Customize & Publish Your Plugins

1. **Edit the repository index**: Update `repository_id`, localized `name`, `description`, and `groups` in [`landrive.repository.json`](landrive.repository.json). Remove any starter examples you do not need, or organize your plugins under `plugins/<name>/` (or grouped paths like `plugins/media/artwork/`).
2. **Replace placeholder namespaces & license**: Replace every `org.example.*` (`plugin_id`, `publisher_id`, and capability IDs) with your own reverse-DNS namespace, update the copyright holder or license in the root and plugin `LICENSE` files to match your own terms (this template uses MIT so you can freely adopt your preferred license), and ensure each plugin keeps its own `landrive.plugin.json`, `README.md`, `BUILD.md`, `LICENSE`, static SVG icon, JSON Schemas, and `Cargo.lock`.
3. **Verify before tagging**: Confirm `pnpm check` passes (along with `cargo test --locked` and `landrive-devkit repository check .` when the SDK toolchain is set up). Whenever you modify an already-released plugin, bump `version` in `landrive.plugin.json`.
4. **Publish to the community directory**: Keep your plugins in your own public GitHub repository, add the **`landrive-plugin`** repository topic, and push a version tag such as **`v1.0.0`** (`vX.Y.Z`). [`Exlany/LanDrive-Community-Plugins`](https://github.com/Exlany/LanDrive-Community-Plugins) will automatically validate and index tagged releases.

## Boundaries & Conventions

- **Immutable commit reads**: LanDrive resolves a remote repository to a single immutable Git commit before reading `landrive.repository.json` and plugin files.
- **Discovery ≠ trust or authorization**: Repository indexing is for source discovery only; signature verification, installation, and user authorization are enforced independently by LanDrive.
- **Source and docs only**: Commit source code, schemas, static SVG icons, lockfiles, and documentation only. Never commit build artifacts (`.wasm`, `.ldplugin`, `.crate`, `target/`), credentials, private keys, or user data.
- **Declarative UI & safe retries**: Standard v1 plugins declare closed-set settings UI (`settings-help` / `settings-form`) in `landrive.plugin.json` without embedding custom HTML/JS. Persistence plugins must preserve the original `operation_id` and query status on unknown outcomes rather than retrying with a new ID.

## Ecosystem & Documentation

**LanDrive Plugin Ecosystem**

- `Exlany/LanDrive` — Main project, Plugin SDK, and DevKit (coming soon as open source)
- `Exlany/LanDrive-Plugins` — Official first-party plugin repository (coming soon as open source)
- [`Exlany/LanDrive-Community-Plugins`](https://github.com/Exlany/LanDrive-Community-Plugins) — Public community plugin aggregation directory
- [`Exlany/LanDrive-Plugin-Indexers`](https://github.com/Exlany/LanDrive-Plugin-Indexers) — Public plugin indexers repository

**Documentation** *(detailed guides under `docs/` are currently written primarily in Chinese)*

- [Development & Verification](docs/development.md) · [Agent Skills](docs/agent-skills.md) · [Repository Layout](docs/repository-layout.md) · [Publishing](docs/publishing.md) · [Troubleshooting](docs/troubleshooting.md)
- [CONTRIBUTING.md](CONTRIBUTING.md) · [SECURITY.md](SECURITY.md) · [CHANGELOG.md](CHANGELOG.md) · [AGENTS.md](AGENTS.md)
