# Spec: Workspace Model (P3.1)

## What it does
Represents a single-folder workspace. Tracks current workspace and recent workspaces.

## Behavior
- Open a single folder as workspace.
- Track recent workspaces in a persisted JSON file.
- Mark missing recent paths as unavailable; allow removal.
- One workspace per window (model-level).

## Edge cases
- Path does not exist: error/unavailable.
- Duplicate recents: dedupe by canonical path.
- Corrupt recents file: recover with empty/default.

## Reference read
- `FLEET_REF/reconstructed/src/fleet.frontend/fleet/frontend/workspace/RecentWorkspace.java`
- `FLEET_REF/reconstructed/src/fleet.frontend/fleet/frontend/workspace/RecentWorkspaceKt.java`
- `FLEET_REF/reconstructed/src/fleet.frontend/fleet/frontend/workspace/RecentWorkspaceWorkerKt.java`
