# Spec: Keymaps and Action System

## What it does
Maps keyboard shortcuts to named actions. Supports bundled keymaps (Fleet, IntelliJ, VSCode, etc.) and user overrides. Actions are identifiable by stable IDs.

## What the user sees
- Keyboard shortcuts trigger actions (open file, save, go-to, etc.).
- Keymap selection in settings.
- Shortcut conflicts resolved by context/priority.

## Edge cases
- Platform-specific modifiers (Cmd vs Ctrl).
- Chord/sequence shortcuts.
- Action disabled when context not applicable.
- User keymap overrides bundled keymap.

## Reference read
- `FLEET_REF/reconstructed/src/fleet.plugins.keymap.frontend/fleet/keymap/fleet.json`
- `FLEET_REF/reconstructed/src/fleet.plugins.keymap.frontend/fleet/keymap/intellij.json`
- `FLEET_REF/reconstructed/src/fleet.plugins.keymap.frontend/default_user_keymap.json`
- `FLEET_REF/reconstructed/src/fleet.frontend/fleet/frontend/keymap/` (KeymapEntity, KeymapLoader, KeymapBinding, etc.)
- `FLEET_REF/reconstructed/src/fleet.frontend/fleet/frontend/actions/` (action IDs/registry)
