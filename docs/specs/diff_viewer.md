# Spec: Diff Viewer

## What it does
Shows side-by-side or inline diffs for file changes, commit diffs, and conflict comparisons.

## What the user sees
- Diff view with added/removed/modified hunks.
- Navigation between hunks.
- Syntax highlighting in diff when possible.

## Edge cases
- Binary files: show "binary diff" message.
- Large diffs: virtualize.
- Line ending differences.

## Reference read
- `FLEET_REF/reconstructed/src/fleet.plugins.diff.frontend/`
- `FLEET_REF/reconstructed/src/fleet.plugins.diff.common/`
- `FLEET_REF/reconstructed/src/util-diff/`
- `FLEET_REF/reconstructed/src/fleet.plugins.vcs/`
- `FLEET_REF/reconstructed/src/fleet.frontend.ui/fleet/frontend/ui/`
