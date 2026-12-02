# Spec: Theme Editor Foundation (P1.5)

## What it does
Provides a basic theme editor: load a theme, list/edit colors, live-preview changes in the running app, and save to disk.

## Behavior
- Show theme color keys and values.
- Edit a color value; apply immediately to the active theme (live preview).
- Save modified theme to a JSON file on disk.

## Edge cases
- Invalid color input: reject or show error, keep previous value.
- Save preserves theme structure.

## Reference read
- `FLEET_REF/reconstructed/src/fleet.frontend/fleet/frontend/theme/` (theme editing behavior)
- `FLEET_REF/reconstructed/src/fleet.themes/fleet/themes/*.json`
