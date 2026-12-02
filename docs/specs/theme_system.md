# Spec: Theme System (3 themes plus accent)

## What it does
Loads and applies Fleet's 3 bundled themes and supports an accent color. Themes define UI colors, editor colors, and token/syntax colors.

## What the user sees
- Theme selection (dark, dark purple, light - matching Fleet bundled themes).
- Immediate UI update on theme change.
- Accent color applied to highlights, selections, focus rings, active elements.

## Edge cases
- Missing theme key: fall back to sensible default, log warning.
- Invalid theme JSON: report error, keep previous theme.
- Theme file changes (user theme): reload if watching enabled.
- Contrast/readability for syntax tokens.

## Reference read
- `FLEET_REF/reconstructed/src/fleet.themes/fleet/themes/dark.json`
- `FLEET_REF/reconstructed/src/fleet.themes/fleet/themes/dark_purple.json`
- `FLEET_REF/reconstructed/src/fleet.themes/fleet/themes/light.json`
- `FLEET_REF/reconstructed/src/fleet.frontend/fleet/frontend/theme/` (ThemesKt, FleetThemeEntity, ThemeEntity, etc.)
