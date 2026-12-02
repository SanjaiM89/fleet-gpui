# Spec: Keymap Engine (P2.2)

## What it does
Parses Fleet keymap JSON, resolves key chords to actions, supports platform modifier remap and conflict resolution.

## Behavior
- Parse keymap entries with platform keys (`key`, `mac`, `windows`, `linux`).
- Resolve single key and multi-step chord sequences to action IDs.
- Platform modifier remap: choose binding for target platform.
- Conflict resolution: deterministic (later/more specific binding wins as documented).

## Edge cases
- JSONC comments in keymap files.
- Unknown action IDs: still resolve (registry checks separately).
- Prefix chord pending state.

## Reference read
- `FLEET_REF/reconstructed/src/fleet.plugins.keymap.frontend/fleet/keymap/fleet.json`
- `FLEET_REF/reconstructed/src/fleet.plugins.keymap.frontend/fleet/keymap/intellij.json`
- `FLEET_REF/reconstructed/src/fleet.frontend/fleet/frontend/keymap/`
