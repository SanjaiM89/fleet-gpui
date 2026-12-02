# Spec: Theme Provider (P1.4)

## What it does
Provides the active theme to GPUI views via a global. Supports live theme switching without restart.

## Behavior
- A GPUI global holds the current theme (resolved colors, metadata, id).
- Views read theme colors from the global.
- Switching theme updates the global and triggers repaint/refresh so UI updates live.
- Bundled themes (dark, dark_purple, light) are loadable from imported assets.

## Edge cases
- Invalid theme selection: keep previous theme.
- Missing color key: fallback to transparent/default.

## Reference read
- `FLEET_REF/reconstructed/src/fleet.frontend/fleet/frontend/theme/ThemesKt.java` (theme state/switching behavior)
- `FLEET_REF/reconstructed/src/fleet.frontend/fleet/frontend/theme/FleetThemeEntity.java`
