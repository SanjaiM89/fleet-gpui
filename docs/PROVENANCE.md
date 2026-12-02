# Provenance

This file records where reference assets were imported from, what was reconstructed, and open license decisions. Source citations for behavior live here and in `docs/MAPPING.md`, never in code comments (L5).

## Porting policy (P0.8)

We read Fleet to learn behaviour; we implement idiomatic Rust/GPUI; we do not translate JVM structure.

## Reference root

- `FLEET_REF=/home/sanjaim/Desktop/Projects/REV---jetbrains_fleet` (read-only, not modified)

## Imported / reusable assets (section 5)

| Asset | FLEET_REF path | License/notes | Status |
|---|---|---|---|
| Themes (3) | `reconstructed/src/fleet.themes/fleet/themes/dark.json` | reference data; imported with provenance | IMPORTED to `assets/imported/themes/dark.json` (P1.4) |
| Themes (3) | `reconstructed/src/fleet.themes/fleet/themes/dark_purple.json` | reference data; imported with provenance | IMPORTED to `assets/imported/themes/dark_purple.json` (P1.4) |
| Themes (3) | `reconstructed/src/fleet.themes/fleet/themes/light.json` | reference data; imported with provenance | IMPORTED to `assets/imported/themes/light.json` (P1.4) |
| Keymap - Fleet | `reconstructed/src/fleet.plugins.keymap.frontend/fleet/keymap/fleet.json` | reference data | NOT IMPORTED YET |
| Keymap - IntelliJ | `reconstructed/src/fleet.plugins.keymap.frontend/fleet/keymap/intellij.json` | reference data | NOT IMPORTED YET |
| Keymap - Visual Studio | `reconstructed/src/fleet.plugins.keymap.frontend/fleet/keymap/visual-studio.json` | reference data | NOT IMPORTED YET |
| Keymap - VSCode plugin | `reconstructed/src/fleet.plugins.keymaps.VSCode.frontend/vscode.json` | reference data | NOT IMPORTED YET |
| Keymap - IJ Classic | `reconstructed/src/fleet.plugins.keymaps.IJClassic.frontend/ij-classic.json` | reference data | NOT IMPORTED YET |
| Keymap - Emacs | `reconstructed/src/fleet.plugins.keymaps.Emacs.frontend/emacs.json` | reference data | NOT IMPORTED YET |
| Keymap - Eclipse | `reconstructed/src/fleet.plugins.keymaps.Eclipse.frontend/eclipse.json` | reference data | NOT IMPORTED YET |
| Keymap - SublimeText | `reconstructed/src/fleet.plugins.keymaps.SublimeText.frontend/sublimeText.json` | reference data | NOT IMPORTED YET |
| Default user keymap | `reconstructed/src/fleet.plugins.keymap.frontend/default_user_keymap.json` | reference data | NOT IMPORTED YET |
| Icons | `reconstructed/src/fleet.frontend.resources/frontend/icons/` | imported with provenance; verify license before redistribution | IMPORTED to `assets/imported/icons/` (P2.3) |
| Icons (alt) | `reconstructed/src/fleet.frontend/fleet/frontend/icons/` | verify | NOT IMPORTED YET |
| Fonts - JetBrains Mono | `reconstructed/src/fleet.frontend.resources/frontend/fonts/JetBrainsMono/` | OFL.txt present at `.../JetBrainsMono/OFL.txt`; AUTHORS.txt present | IMPORTED to `assets/imported/fonts/JetBrainsMono/` (P2.3) |
| Fonts - Inter | `reconstructed/src/fleet.frontend.resources/frontend/fonts/Inter/` | LICENSE.txt present at `.../Inter/LICENSE.txt` | IMPORTED to `assets/imported/fonts/Inter/` (P2.3) |
| Fonts - NotoColorEmoji | `reconstructed/src/fleet.frontend.resources/frontend/fonts/NotoColorEmoji/` | LICENSE present at `.../NotoColorEmoji/LICENSE` | NOT IMPORTED YET |
| Action IDs | decompiled action registry under `reconstructed/src/fleet.frontend/fleet/frontend/actions/` and `*/actions/*ActionId*.java` | reconstruct from behavior, do not copy decompiled bodies | NOT RECONSTRUCTED YET |

## Reconstructed (clean room)

- All Rust/GPUI code will be written from specs in `docs/specs/` after reading reference behavior (L5).
- No decompiled bodies, no decompiler artefacts, no source citations in code comments.

## Not imported / out of scope

- Proprietary binaries, JetBrains branding beyond what section 5 allows, licensing/auth/telemetry, plugin marketplace, IntelliJ backend bridge, JCEF internals, etc. (see prompt section 4 WON'T).

## Product identity (P0.3)

| Field | Value |
|---|---|
| APP_NAME | `keel` |
| APP_DISPLAY_NAME | `Keel` |
| CRATE_PREFIX | `keel` |
| BINARY_NAME | `keel` |
| GitHub repo | `SanjaiM89/fleet-gpui` (repo name contains "fleet" per initial variable; crate/binary/package names in-repo do NOT use "fleet" or "jetbrains") |

All crates, binaries, and packages inside this work repo will use the `keel`/`keel_*` prefix. No "Fleet" or "JetBrains" in crate, binary, or package names.

## Open decisions (owner must decide)

| Decision | Status | Notes |
|---|---|---|
| LICENSE for this repo | **BLOCKER - owner must decide** | No license file added. Do not assume Apache/MIT/proprietary. |
| Product name/branding final confirmation | **OPEN - owner may override** | Provisional name `Keel` chosen in P0.3; owner can rename before public release. |
| Public release | **BLOCKER - owner must decide** | Repo is private; do not make public (L7). |

## AppImage

- Packaging scaffold added (`scripts/package-appimage.sh`, `packaging/linux/keel.desktop`). Release build and AppDir prepared locally on 2026-12-02, but `appimagetool`/`linuxdeploy` not available in environment; `.AppImage` not produced. Gap: install appimagetool and rerun script to emit `dist/keel-<version>-x86_64.AppImage` + sha256.
