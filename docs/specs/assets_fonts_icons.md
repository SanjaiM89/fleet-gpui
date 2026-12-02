# Spec: Fonts and Icons (P2.3)

## What it does
Imports allowed fonts and icons with provenance. Sets default editor/UI font and renders file-tree icons.

## Behavior
- Load JetBrains Mono fonts into GPUI text system.
- Use JetBrains Mono as default font in app UI.
- Render file-tree icons (folder/file SVG) in the UI.

## Edge cases
- Missing font: fall back to system font.
- Missing icon: render without icon.

## Reference read
- `FLEET_REF/reconstructed/src/fleet.frontend.resources/frontend/fonts/JetBrainsMono/`
- `FLEET_REF/reconstructed/src/fleet.frontend.resources/frontend/icons/`
