# Spec: Theme JSON Loader (P1.1)

## What it does
Loads Fleet theme JSON files into typed Rust structures and supports semantic round-trip (load -> serialize -> semantically equal to original).

## Data model
- Top-level: `meta`, `colors`, `textAttributes`, `palette`.
- `meta`: `theme.name` (string), `theme.kind` (string), `theme.version` (number/int).
- `colors`: map of semantic color key -> palette ref or color value string.
- `textAttributes`: map of attribute key -> object with optional fields: `foregroundColor`, `backgroundColor`, `fontStyle`, `fontWeight`, `textDecoration`, `border`, `scrollbarMarkColor`; unknown keys preserved.
- `palette`: map of palette name -> color string (hex).

## Edge cases
- Preserve unknown keys in textAttributes for forward compatibility.
- Semantic comparison ignores JSON formatting/whitespace; key order treated semantically.
- All three bundled themes must load and round-trip.

## Reference read
- `FLEET_REF/reconstructed/src/fleet.themes/fleet/themes/dark.json`
- `FLEET_REF/reconstructed/src/fleet.themes/fleet/themes/dark_purple.json`
- `FLEET_REF/reconstructed/src/fleet.themes/fleet/themes/light.json`
- `FLEET_REF/reconstructed/src/fleet.frontend/fleet/frontend/theme/` (theme entity/loader behavior)
