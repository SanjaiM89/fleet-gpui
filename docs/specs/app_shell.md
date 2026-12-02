# Spec: App Shell and Welcome Screen

## What it does
Provides the top-level application window, startup flow, and welcome/recent-workspaces experience. On launch with no workspace, shows welcome screen. On launch with a workspace argument or recent selection, opens the workspace.

## What the user sees
- A native window with titlebar (or custom titlebar), main content area, and optional tool panels.
- Welcome screen: app branding area, "Open..." action, recent workspaces/projects list, quick actions (new file/open folder/clone - as supported).
- Recent workspaces persisted across launches; selecting one opens it.

## Edge cases
- No recent workspaces: show empty state with open action.
- Recent path no longer exists: show it as unavailable and allow removal.
- Multiple windows/workspaces: each window bound to one workspace.
- Startup errors (bad config, missing fonts): degrade gracefully, log, show notification.

## Reference read
- `FLEET_REF/reconstructed/src/fleet.frontend/fleet/frontend/` (frontend app/window modules)
- `FLEET_REF/reconstructed/src/fleet.frontend.ui/fleet/frontend/ui/` (UI shell components)
- `FLEET_REF/reconstructed/src/fleet.frontend.resources/` (icons/fonts/resources)
- `FLEET_REF/README.md`, `FLEET_REF/GOAL_CONTRACT.md` (context; GOAL_CONTRACT superseded)
