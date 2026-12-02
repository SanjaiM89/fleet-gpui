# Mapping

Source citations live only in this file (and PROVENANCE), never in code comments (L5).

| Fleet concept / source path | Keel crate/module | Spec | Status | Notes |
|---|---|---|---|---|
| `fleet.themes/fleet/themes/*.json`, `fleet.frontend/fleet/frontend/theme/` | `crates/keel_theme` | `docs/specs/theme_loader.md` | DONE | P1.1 theme JSON loader; round-trip for dark/dark_purple/light |
| `fleet.themes/.../ThemeLoaderKt.java`, `ColorSerializerKt.java` | `crates/keel_theme` | `docs/specs/theme_palette.md` | DONE | P1.2 palette resolution; snapshots in crates/keel_theme/snapshots |
| `fleet.themes/.../DynamicThemesKt.java`, `AccentColor.java` | `crates/keel_theme/src/accent.rs` | `docs/specs/theme_accent.md` | DONE | P1.3 accent palettes/helpers |
| `fleet.frontend/fleet/frontend/theme/ThemesKt.java` | `crates/keel_theme/src/theme_global.rs`, `crates/keel/src/main.rs` | `docs/specs/theme_provider.md` | DONE | P1.4 GPUI global theme provider, live switch |
| `fleet.frontend/fleet/frontend/theme/` | `crates/keel/src/main.rs` | `docs/specs/theme_editor.md` | DONE | P1.5 theme editor foundation (live edit+save) |
| `fleet.frontend/fleet/frontend/actions/*`, `*ActionId*.java`, keymap JSONs | `crates/keel_actions` | `docs/specs/actions.md` | DONE | P2.1 action registry; 342 IDs in data/action_ids.txt |
| `fleet.plugins.keymap.frontend/fleet/keymap/*.json`, `fleet.frontend/fleet/frontend/keymap/` | `crates/keel_keymap` | `docs/specs/keymap_engine.md` | DONE | P2.2 keymap parser+resolve |
| `fleet.frontend.resources/frontend/fonts`, `.../icons` | `crates/keel/src/main.rs`, `assets/imported/*` | `docs/specs/assets_fonts_icons.md` | DONE | P2.3 fonts+icons import and render |
| `fleet.frontend/fleet/frontend/settings/*`, `fleet.plugins.settings.frontend/*` | `crates/keel_settings`, `crates/keel/src/main.rs` | `docs/specs/settings.md` | DONE | P2.4 settings store + basic UI |\n| `fleet.frontend/fleet/frontend/workspace/RecentWorkspace*.java` | `crates/keel_workspace` | `docs/specs/workspace_model.md` | DONE | P3.1 workspace model single-folder + recents |\n| `fleet.frontend/fleet/frontend/util/WelcomeScreenUtilKt.java`, `fleet.frontend/fleet/frontend/workspace/*` | `crates/keel/src/main.rs`, `crates/keel_workspace` | `docs/specs/app_shell.md` | DONE | P3.2 welcome/app shell, recents, open path |\n| `fleet.frontend/fleet/frontend/layout/*` | `crates/keel_layout`, `crates/keel/src/main.rs` | `docs/specs/windows_layout.md` | DONE | P3.3 layout model + basic panel/tab UI |\n| `fleet.plugins.filetree.frontend/*` | `crates/keel_filetree`, `crates/keel/src/main.rs` | `docs/specs/file_tree.md` | DONE | P3.4 file tree basic |\n