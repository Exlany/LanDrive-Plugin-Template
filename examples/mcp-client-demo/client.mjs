#!/usr/bin/env node
/**
 * Minimal zero-dependency LanDrive MCP (2026-07-28) & v1 OAuth discovery demo.
 *
 * Usage:
 *   node examples/mcp-client-demo/client.mjs --dry-run
 *   LANDRIVE_SERVER_URL=https://... LANDRIVE_ACCESS_TOKEN=... node examples/mcp-client-demo/client.mjs
 */

const MCP_PROTOCOL_VERSION = "2026-07-28";

export function buildInitializeRequest(id = 1) {
  return {
    jsonrpc: "2.0",
    id,
    method: "initialize",
    params: {
      protocolVersion: MCP_PROTOCOL_VERSION,
      capabilities: {},
      clientInfo: {
        name: "landrive-mcp-client-demo",
        version: "0.1.0",
      },
    },
  };
}

export function buildToolCallRequest(id, name, args = {}) {
  return {
    jsonrpc: "2.0",
    id,
    method: "tools/call",
    params: { name, arguments: args },
  };
}

async function discoverProtectedResource(serverUrl) {
  const url = new URL("/.well-known/oauth-protected-resource/mcp", serverUrl);
  const res = await fetch(url, { headers: { Accept: "application/json" } });
  if (!res.ok) {
    throw new Error(`PRM discovery failed with HTTP ${res.status}`);
  }
  return res.json();
}

async function callMcp(serverUrl, accessToken, payload) {
  const url = new URL("/mcp", serverUrl);
  const res = await fetch(url, {
    method: "POST",
    headers: {
      "Content-Type": "application/json",
      Accept: "application/json",
      "MCP-Protocol-Version": MCP_PROTOCOL_VERSION,
      Authorization: `Bearer ${accessToken}`,
    },
    body: JSON.stringify(payload),
  });
  if (res.status === 401) {
    throw new Error(
      `Unauthorized (401). Inspect WWW-Authenticate: ${res.headers.get("www-authenticate") ?? "none"}`,
    );
  }
  if (!res.ok) {
    throw new Error(`MCP call failed with HTTP ${res.status}`);
  }
  return res.json();
}

async function main() {
  if (process.argv.includes("--dry-run")) {
    const initReq = buildInitializeRequest(1);
    const listReq = buildToolCallRequest(2, "landrive_list_files", { limit: 20 });
    if (initReq.params.protocolVersion !== MCP_PROTOCOL_VERSION) {
      throw new Error("Unexpected MCP protocol version");
    }
    if (listReq.params.name !== "landrive_list_files") {
      throw new Error("Unexpected tool name");
    }
    console.log(
      JSON.stringify(
        {
          dry_run: true,
          protocol_version: MCP_PROTOCOL_VERSION,
          sample_requests: [initReq, listReq],
        },
        null,
        2,
      ),
    );
    return;
  }

  const serverUrl = process.env.LANDRIVE_SERVER_URL;
  const accessToken = process.env.LANDRIVE_ACCESS_TOKEN;
  if (!serverUrl || !accessToken) {
    console.error(
      "Set LANDRIVE_SERVER_URL and LANDRIVE_ACCESS_TOKEN, or pass --dry-run for offline verification.",
    );
    process.exitCode = 1;
    return;
  }

  const prm = await discoverProtectedResource(serverUrl);
  console.log("Discovered PRM resource:", prm.resource);

  const init = await callMcp(serverUrl, accessToken, buildInitializeRequest(1));
  console.log("MCP initialize response:", JSON.stringify(init, null, 2));

  const files = await callMcp(
    serverUrl,
    accessToken,
    buildToolCallRequest(2, "landrive_list_files", { limit: 10 }),
  );
  console.log("landrive_list_files response:", JSON.stringify(files, null, 2));
}

if (import.meta.url === `file://${process.argv[1]}`) {
  main().catch((err) => {
    console.error(err.message);
    process.exitCode = 1;
  });
}
