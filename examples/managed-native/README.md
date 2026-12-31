# Managed native text size

This capability-only example counts UTF-8 bytes locally. It requests no network access or persistent state. See [BUILD.md](BUILD.md) to run the handler with synthetic input.

The [manifest](landrive.plugin.json) uses the existing managed native process v1 contract. The [schema snapshot](../../contracts/managed-native-process-v1.schema.json) comes from `Exlany/LanDrive` (main project, coming soon as open source; commit `766c1dd`, `contracts/plugins/managed-native-process-v1.schema.json`). It is separate from the older Wasm SDK pin in `sdk-source.json`. The current community scanner requires Wasm manifest fields, so this example stays outside the source index.

The following targets are synthetic fixtures. The current main branch has no catalog installation path for managed native plugins.

| OS | Architecture | Package entry |
| --- | --- | --- |
| linux | x86_64 | bin/linux-x86_64/text-size |
| windows | x86_64 | bin/windows-x86_64/text-size.exe |

Each target describes the UTF-8 bytes of the literal prefix `fixture:` followed by its entry path, with no newline. These are deliberately synthetic bytes. Before packaging a real implementation, keep only built targets, implement the LanDrive runtime transport, and replace each byte_length and sha256 with the length and lowercase SHA-256 of that executable. Never package the local harness as a runtime adapter.

Run **pnpm test** at the repository root to check the manifest, target bytes and [release field comparisons](../../docs/publishing.md). The source lock and GitHub asset digest are simulated. The tests never contact GitHub or verify the origin of a release.
