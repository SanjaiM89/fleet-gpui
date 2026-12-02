# Spec: Theme Palette Resolution (P1.2)

## What it does
Resolves theme color references to concrete RGBA values. Handles palette indirection and alpha/tint suffixes.

## Behavior
- A color value may be a hex color (`#RRGGBB`, `#RRGGBBAA`, or hex without `#`), a palette key, or a hex with alpha percent suffix (`RRGGBBnn%`).
- Resolution: if value matches a palette key, use the palette entry's resolved color; otherwise parse as literal color.
- Palette entries resolve to literal colors. A missing/invalid color resolves to transparent as a safe fallback (and tests should flag unexpected misses).
- Output: concrete RGBA (8-bit channels).

## Edge cases
- `Transparent` and named palette keys.
- Alpha percent suffix (e.g. `FFFFFF50%`).
- Hex with or without leading `#`.
- Case-insensitive hex parsing.

## Reference read
- `FLEET_REF/reconstructed/src/fleet.themes/fleet/themes/ThemeLoaderKt.java` (stringToColor, toFleetThemeFormat behavior)
- `FLEET_REF/reconstructed/src/fleet.themes/fleet/themes/serialization/ColorSerializerKt.java`
- `FLEET_REF/reconstructed/src/fleet.themes/fleet/themes/serialization/ColorAsStringSerializer.java`
- `FLEET_REF/reconstructed/src/fleet.themes/fleet/themes/serialization/PaletteSerializer.java`
