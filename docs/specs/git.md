# Spec: Git

## What it does
Integrates Git: status, gutter diff markers, commit flow, branches, blame, and history.

## What the user sees
- Modified/added/deleted indicators in file tree and gutter.
- Commit panel with staged/unstaged changes, message, commit action.
- Branch selector, blame annotations, log/history view.

## Edge cases
- Repo not present: hide/disable Git features gracefully.
- Large repos: avoid blocking UI on status.
- Merge conflicts: show conflict state.
- Auth/credential prompts handled by system git.

## Reference read
- `FLEET_REF/reconstructed/src/fleet.plugins.git.frontend/`
- `FLEET_REF/reconstructed/src/fleet.plugins.vcs/` (VCS modules)
- `FLEET_REF/reconstructed/src/fleet.frontend/fleet/frontend/` (gutter/status UI)
