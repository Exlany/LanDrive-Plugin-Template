# Track 2 GPUI Sandboxed View Demo (`landrive:ui/gpui-view@0.1.0`)

> [!NOTE]
> **Experimental / Non-Indexed Example**: This demo is not indexed in `landrive.repository.json` and is not a production plugin. Standard v1 plugins declare closed-set `settings-help` / `settings-form` contributions in `landrive.plugin.json`.

This example demonstrates how a third-party plugin builds a native GPUI Retained Display List using `landrive-plugin-ui-sdk` and declares it in `landrive.plugin.json` under `ui_views`.

## Key guarantees

- Runs exclusively on a dedicated background Wasmtime worker thread (never on the 120Hz GPUI main thread).
- Zero WASI imports (no filesystem, network, or environment access).
- Every runtime bridge call is OCAP-attenuated to the exact `allowed_capabilities` listed in `ui_views` and instantly invalidated on revocation.
- Static package inspection (`landrive-plugin-package`) validates `ui_views` entries, `.wasm` component headers, and capability bindings before installation.

## Files

- `src/lib.rs`: Ergonomic `DisplayListBuilder` usage producing a bounded `RetainedDisplayList`.
- `ui-view-manifest-snippet.json`: Example `ui_views` array entry for `landrive.plugin.json`.
