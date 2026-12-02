# Spec: Syntax Highlighting

## What it does
Provides syntax highlighting for source files using Tree-sitter grammars and/or TextMate bundles as available in reference assets.

## What the user sees
- Colored tokens in editor based on theme syntax rules.
- Language detection by file extension/name.

## Edge cases
- Unknown language: plain text fallback.
- Large files: incremental parsing/highlighting.
- Grammar errors: degrade gracefully.

## Reference read
- `FLEET_REF/reconstructed/src/fleet.themes/fleet/themes/` (theme token colors)
- `FLEET_REF/reconstructed/src/fleet.language.*/` (language modules)
- `FLEET_REF/reconstructed/src/fleet.grammars/` or grammar assets under `FLEET_REF/` (to be located during P2.3)
