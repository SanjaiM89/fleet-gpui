# Mapping

> Status: partial, evolving. This file maps reference-observed areas to Keel crates/modules and specs. Citations are to reference paths for traceability; no decompiled source is copied into implementation files.

| Area | Reference (read-only) | Keel implementation | Spec | Status |
|---|---|---|---|---|
| Theme system | `FLEET_REF/reconstructed/src/fleet.themes/*` | `crates/keel_theme`, `crates/keel/src/main.rs` | `docs/specs/theme_*.md` | foundation |
| Actions/keymaps | `FLEET_REF/reconstructed/src/fleet.frontend.actions/*`, keymap JSONs | `crates/keel_actions`, `crates/keel_keymap` | `docs/specs/actions.md`, `keymaps_actions.md` | foundation |
| Fonts/icons | `FLEET_REF/frontend/*/assets/*` (provenance recorded) | `assets/imported/*`, app loading in `crates/keel` | `docs/specs/assets_fonts_icons.md` | foundation |
| Settings | `FLEET_REF/reconstructed/src/fleet.settings/*` | `crates/keel_settings`, settings panel in `crates/keel` | `docs/specs/settings.md` | foundation |
| Workspace/welcome | `FLEET_REF/reconstructed/src/fleet.frontend.workspace/*` | `crates/keel_workspace`, welcome flow in `crates/keel` | `docs/specs/workspace_model.md` | foundation |
| Layout | `FLEET_REF/reconstructed/src/fleet.frontend.layout/*` | `crates/keel_layout`, app layout in `crates/keel` | `docs/specs/windows_layout.md` | foundation |
| File tree | `FLEET_REF/reconstructed/src/fleet.frontend.filetree/*` | `crates/keel_filetree`, app tree panel | `docs/specs/file_tree.md` | foundation |
| Editor | `FLEET_REF/reconstructed/src/fleet.frontend.editor/*` | `crates/keel_editor`, editor render/input in `crates/keel` | `docs/specs/editor.md` | foundation |
| Go to / find | `FLEET_REF/reconstructed/src/fleet.frontend.goto/*` | goto/find panels in `crates/keel`, `crates/keel_search` | `docs/specs/goto_find.md` | foundation |
| Syntax | `FLEET_REF/reconstructed/src/fleet.frontend.syntax/*` | syntect highlighting in `crates/keel` | `docs/specs/syntax_highlighting.md` | foundation |
| Notifications | `FLEET_REF/reconstructed/src/fleet.frontend.notification/*` | `crates/keel_notifications` | `docs/specs/notifications.md` | foundation |
| Image viewer | `FLEET_REF/reconstructed/src/fleet.frontend.image/*` | image open/render in `crates/keel` | `docs/specs/image_viewer.md` | foundation |
| Markdown preview | `FLEET_REF/reconstructed/src/fleet.frontend.markdown/*` | `crates/keel_markdown` | `docs/specs/markdown_preview.md` | foundation |
| Git | `FLEET_REF/reconstructed/src/fleet.frontend.git/*` | `crates/keel_git`, git panel in `crates/keel` | `docs/specs/git.md` | foundation |
| Diff viewer | `FLEET_REF/reconstructed/src/fleet.frontend.diff/*` | `crates/keel_diff`, diff panel in `crates/keel` | `docs/specs/diff_viewer.md` | foundation |
| Local history | `FLEET_REF/reconstructed/src/fleet.frontend.local.history/*` | `crates/keel_local_history`, history panel | `docs/specs/local_history.md` | foundation |
| Run | `FLEET_REF/reconstructed/src/fleet.run/*` | `crates/keel_run`, run panel | `docs/specs/run_configurations.md` | foundation |
| Terminal | `FLEET_REF/reconstructed/src/fleet.terminal/*` | `crates/keel_terminal`, terminal panel | `docs/specs/terminal.md` | foundation |
| LSP | `FLEET_REF/reconstructed/src/fleet.lsp/*` | `crates/keel_lsp`, diagnostics/hover/definition/completion wiring | `docs/specs/lsp_client.md` | foundation |
| AppImage packaging | Linux packaging convention | `scripts/package-appimage.sh`, `packaging/linux/*` | `docs/specs/*` / P9.4 | foundation |

## Notes
- "foundation" means implemented enough to compile/test/demo in limited scope, not full Fleet parity.
- Every card requires evidence in `docs/LEDGER.md`; this mapping does not replace per-card DoD verification.
