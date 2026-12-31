# Security Policy

## Reporting a Vulnerability

Please report security vulnerabilities privately using GitHub's [Private Vulnerability Reporting](https://github.com/Exlany/LanDrive-Plugin-Template/security/advisories/new) feature. If private reporting is unavailable, open a minimal issue asking maintainers for a private contact channel—never attach credentials, user data, or exploitable vulnerability details in a public issue.

## Trust & Repository Boundaries

- Repository indexes (`landrive.repository.json`) and plugin manifests (`landrive.plugin.json`) are descriptive metadata only. Source discovery does **not** imply publisher trust, signature verification, installation approval, or runtime authorization.
- Consumers must resolve a remote repository to a single immutable Git commit, read all files from that commit, and reject symbolic links, special files, and out-of-bounds paths.
- Building Rust source code executes `build.rs` build scripts and procedural macros; only build source repositories and dependencies you trust.
- Real user authorization, service configuration, and data operations are managed exclusively by LanDrive.
