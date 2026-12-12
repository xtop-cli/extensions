# Changelog

## 2026-12-11

- `xtop-extension-mcp` is standalone legacy: the standard kernel no longer
  provides `xtop mcp` or the `mcp-extension` feature. Runtime extensions are
  `process_json_v1` addons installed with `xtop extension install`;
  `xtop-extension-api 0.1.1` remains the author contract.

## 2026-12-09

- `xtop-extension-mcp`: split the crate into `tools` (tool table generated
  from Samurai's action constants), `params` (MCP arguments → plugin params),
  and `server` (JSON-RPC stdio loop and handlers). `McpExtension` and its
  `Extension` implementation stay at the crate root; behavior and wire
  output are unchanged.

## 2026-11-21

- Relicensed Xscriptor-authored material under GPL-3.0-or-later; user
  contributions keep the license chosen by their authors.
