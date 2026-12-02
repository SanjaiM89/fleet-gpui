# Spec: Local History

## What it does
Tracks local file changes over time, allowing users to view and restore previous versions.

## What the user sees
- History view for a file/directory.
- Diff against current or previous revision.
- Restore action.

## Edge cases
- Storage limits/retention.
- Binary files.
- Workspace moves/renames.

## Reference read
- `FLEET_REF/reconstructed/src/fleet.plugins.localHistory.frontend/`
- `FLEET_REF/reconstructed/src/fleet.frontend/fleet/frontend/` (history UI integration)
