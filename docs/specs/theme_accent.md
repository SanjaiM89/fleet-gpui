# Spec: Theme Accent (P1.3)

## What it does
Provides color helpers (withAlpha, lerp) and accent variant palettes as they appear in the reference.

## Behavior
- `withAlpha(color, alpha)` returns color with new alpha (0..1 or 0..255 as specified in API).
- `lerp(a, b, t)` linearly interpolates RGBA channels.
- Accent variants provide palette key->RGBA mappings for accent keys (Accent_160..10, AccentTint_*, AccentIsland/Background/Popup variants).
- Reference has 8 accent variants (Blue, Teal, Green, Yellow, Orange, Magenta, Purple, Violet). Card names 6; implementation covers all 8 from reference.

## Edge cases
- Alpha clamping to 0..1.
- Lerp t clamped or as-is (document choice).

## Reference read
- `FLEET_REF/reconstructed/src/fleet.themes/fleet/themes/DynamicThemesKt.java` (accent palettes, replacePaletteColors)
- `FLEET_REF/reconstructed/src/fleet.themes/fleet/themes/AccentColor.java`
