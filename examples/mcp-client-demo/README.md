# LanDrive Open API & MCP v1 Client Demo

> [!NOTE]
> **Experimental / Non-Indexed Example**: This external Node.js client script is not a Wasm plugin and is not indexed in `landrive.repository.json`.

Minimal zero-dependency Node.js (ESM) client demonstrating how a third-party application or AI agent talks to LanDrive Server's stateless HTTP MCP endpoint (`POST /mcp`, protocol `2026-07-28`) under the v1 OAuth 2.1 + AppGrant model.

## Offline self-check (no Server required)

```bash
node examples/mcp-client-demo/client.mjs --dry-run
```

## Live Server usage

1. Complete the v1 OAuth 2.1 + PKCE (`S256`) flow against your LanDrive Server and obtain a scoped `access_token`.
2. Run the demo:

```bash
LANDRIVE_SERVER_URL="https://landrive.example.invalid" \
LANDRIVE_ACCESS_TOKEN="<YOUR_TOKEN>" \
  node examples/mcp-client-demo/client.mjs
```

> Never commit real tokens, Server URLs, or private credentials to Git.
