# Spec: LSP Client

## What it does
Connects to language servers over LSP for diagnostics, completion, hover, go-to-definition, rename, code actions, and formatting.

## What the user sees
- Diagnostics in editor gutter and problems panel.
- Completion popup, hover tooltips, definition navigation.
- Rename refactor UI, code action menu, format on demand.

## Edge cases
- Server not installed/configured: clear status, no crash.
- Server crash/restart: recover gracefully.
- Slow responses: timeouts and cancellation.
- Position encoding (UTF-8/UTF-16) correctness.

## Reference read
- `FLEET_REF/reconstructed/src/fleet.lsp.protocol/` (LSP protocol modules)
- `FLEET_REF/reconstructed/src/fleet.plugins.lsp/` (LSP plugin modules)
- `FLEET_REF/reconstructed/src/fleet.plugins.lsp.workspace/`
- `FLEET_REF/reconstructed/src/org.eclipse.lsp4j/`
- `FLEET_REF/reconstructed/src/org.eclipse.lsp4j.jsonrpc/`
- Searched: `find $FLEET_REF/reconstructed/src -maxdepth 1 -type d -iname '*lsp*'`
