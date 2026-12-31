# Contributing

This repository serves two distinct audiences. Follow the section that matches your goal.

## 1. Using This Template to Build Your Own Plugin Repository

If you want to build and publish your own LanDrive plugins, **do not open a PR here** to add third-party plugins. Instead, click **Use this template** on GitHub to create your own public repository and follow this checklist:

1. Update `repository_id`, localized `name`, `description`, and `groups` in `landrive.repository.json`.
2. Replace every `org.example.*` `plugin_id`, `publisher_id`, and capability ID with your own reverse-DNS namespace.
3. Remove any starter examples you do not need (along with their `landrive.repository.json` entries) and add your plugins under `plugins/<name>/`.
4. Ensure every plugin includes a valid `landrive.plugin.json`, static SVG icon, JSON Schemas, source code, `README.md`, `BUILD.md`, `LICENSE`, and `Cargo.lock`.
5. Run `pnpm check`, `cargo test --locked`, and `landrive-devkit repository check .` against the SDK commit pinned in `sdk-source.json`.
6. Publish from your own public repository by adding the GitHub topic `landrive-plugin` and pushing a `vX.Y.Z` tag so [`Exlany/LanDrive-Community-Plugins`](https://github.com/Exlany/LanDrive-Community-Plugins) can validate and index it. Always bump `version` in `landrive.plugin.json` for changes to a released plugin.

Official first-party plugins are maintained exclusively by Exlany maintainers in `Exlany/LanDrive-Plugins` (coming soon as open source).

## 2. Contributing to `LanDrive-Plugin-Template` Itself

If you are fixing a bug, updating SDK pins, or improving the starter examples, scripts, or documentation in this template repository:

1. Read [Repository Layout](docs/repository-layout.md) and [Development & Verification](docs/development.md) first (currently in Chinese). If using an AI coding agent, install `landrive-plugin-sdk` per [Agent Skills](docs/agent-skills.md) and follow [AGENTS.md](AGENTS.md).
2. When adding or modifying a starter example, keep `landrive.repository.json` synchronized with the plugin's `landrive.plugin.json`, icon, schemas, source, `README.md`, `BUILD.md`, and `LICENSE`. Whenever permissions, config schemas, or resource limits change, update the matching fixtures and tests.
3. Keep the SDK commit in `Cargo.toml` and bundled contracts aligned with `sdk-source.json`, preserve `Cargo.lock` and `pnpm-lock.yaml`, and run `pnpm test`, `pnpm check`, and affected plugin tests before opening a PR.
4. Verification is layered: component builds and runner execution require matching platform isolation and toolchains. Record exactly what you ran—and what was not verified—in [`.github/PULL_REQUEST_TEMPLATE.md`](.github/PULL_REQUEST_TEMPLATE.md).
5. Use [the bug report form](.github/ISSUE_TEMPLATE/bug_report.yml) for reproducible issues in this template. Report security vulnerabilities privately per [SECURITY.md](SECURITY.md).

## Submission Boundaries

This repository accepts **source code and documentation only**. Never commit credentials, signing keys, user data, or binary build artifacts (`.wasm`, `.ldplugin`, `.crate`, `target/`), and do not distribute build artifacts through GitHub Actions attachments or Releases.
