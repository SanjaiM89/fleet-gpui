# Spec: Settings (JSON files plus UI)

## What it does
Manages user/workspace settings stored in JSON files, with a settings UI for common options.

## What the user sees
- Settings UI with searchable categories.
- Underlying JSON files editable directly.
- Changes applied live where possible.

## Edge cases
- Invalid JSON: show error, preserve last good config.
- Unknown keys: preserve on round-trip.
- Workspace overrides user settings.

## Reference read
- `FLEET_REF/reconstructed/src/fleet.frontend/fleet/frontend/settings/`
- `FLEET_REF/reconstructed/src/fleet.plugins.settings.frontend/`
- `FLEET_REF/reconstructed/src/fleet.kernel/fleet/kernel/` (config/storage patterns)
