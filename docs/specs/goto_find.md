# Spec: Go-to Panel and Find in Path

## What it does
Provides a unified "Go to" panel for everything/file/action/symbol/line/tool navigation, and project-wide find-in-path.

## What the user sees
- Modal/popup panel with query input and categorized results.
- Prefixes or modes for file, action, symbol, line, tool.
- Find in path: query, file filter, case/regex options, results list with previews.

## Edge cases
- Large workspaces: incremental search, debounce, result limits.
- Empty query shows recent/suggested items.
- Fuzzy matching and ranking.
- Binary/large files excluded from text search.

## Reference read
- `FLEET_REF/reconstructed/src/fleet.frontend/fleet/frontend/navigation/` (NavigationActionId, HistoryActionId)
- `FLEET_REF/reconstructed/src/fleet.frontend/fleet/frontend/navigation/` (NavigationActionId, HistoryActionId)
- `FLEET_REF/reconstructed/src/fleet.frontend/fleet/frontend/actions/` (action IDs)
- Searched: `find ... -maxdepth 1 -type d -iname "*goto*"` and `*search*`; no dedicated goto/search plugin dir found at top level - verify during implementation
