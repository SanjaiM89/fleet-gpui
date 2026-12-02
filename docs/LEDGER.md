# Ledger

| Card | Status | Commit | Tests (pass/total) | Evidence (command, date) | Trailer-clean | Notes |
|---|---|---|---:|---|---|---|
| P0.1 | DONE | 816e4e3c713056ba0b98acbd4c3b5bf364424fc4 | N/A | `find/wc/du` audit commands, 2026-12-02 | yes | docs/reference_audit.md created |
| P0.2 | DONE | 9d5678ed81f2f5698abf49052878db7216558783 | N/A | asset path discovery via find/grep, 2026-12-02 | yes | docs/PROVENANCE.md created |
| P0.3 | DONE | 2b56d9eafc83f903bc90c83c575a83a5c0838c4d | N/A | PROVENANCE updated, 2026-12-02 | yes | APP_NAME=keel |
| P0.4 | DONE | 69e872e5a3adcc8b233077281635d2a253b4cd79 | N/A | `RUSTFLAGS="-L native=/tmp/opencode/libs" cargo build -p gpui --example hello_world` -> Finished, 2026-12-02 | yes | Zed SHA 2a1fed50ce8dc9e662fd0035ec577481f90fba25 |
| P0.5 | DONE | 3a18f77257e3ddeace6ff1aea020ce51bae519ed | 0/0 (cargo test --workspace) | `RUSTFLAGS="-L native=/tmp/opencode/libs" cargo build --workspace` Finished 2m19s; `cargo run -p keel` launched 5s under DISPLAY=:1 no crash; fmt/clippy clean, 2026-12-02 | yes | rust-toolchain 1.100.0; gpui rev 2a1fed50ce8dc9e662fd0035ec577481f90fba25; xkbcommon-x11-dev missing, used local .so symlink workaround |
| P0.6 | DONE | a4e49a420486fcdebf0e02be0dd5ac02ce540bab | N/A | `ls docs/specs/*.md | wc -l` => 18; all have Reference read; no "(if present)" markers remain, 2026-12-02 | yes | MUST feature specs created |
| P0.7 | DONE | 3710787789fcdc9283a0ff2325148dd950b89425 | 0/0 | local: `cargo fmt --all -- --check` clean; `cargo clippy --workspace --all-targets -- -D warnings` clean; `cargo test --workspace` ok 0 passed; `cargo build --workspace --release` Finished 1m51s, 2026-12-02 | yes | .github/workflows/ci.yml added; local equivalent green |
| P0.8 | DONE | 5520ebae3edd91d3f86e54568893ae3ad2a3d5ce | N/A | PROVENANCE.md updated with porting policy, 2026-12-02 | yes | end of translation policy |
| P1.1 | DONE | 6a9dc9031e72b07c361ac38c134adcd75151d880 | 3/3 (keel_theme -- theme_round_trip) | `cargo test -p keel_theme -- theme_round_trip` 3 passed; fmt/clippy clean; workspace tests green, 2026-12-02 | yes | Theme JSON loader round-trip |
| P1.2 | DONE | 6ecd0533a5113bcefb1d37dc0bd8505d2acfd240 | 4/4 (keel_theme total incl palette_resolve) | `cargo test -p keel_theme -- palette_resolve` 1 passed; workspace 4 passed; snapshots committed, 2026-12-02 | yes | Palette indirection + 7-digit hex leniency |
| P1.3 | DONE | f7624ec7a38e92165f8aca79cc8c2c04f937db4e | 6/6 (keel_theme) | `cargo test -p keel_theme` 6 passed (tint_math, accent_golden_values); fmt/clippy clean, 2026-12-02 | yes | 8 accent variants from reference; golden values 5 keys x 2 themes |
| P1.4 | DONE | 68d73f2db0024820337b69a18450d60148f83780 | 6/6 (keel_theme) | build ok; `timeout 4s cargo run -p keel` launched under DISPLAY=:1 no crash; theme global + observe_global wired; click/T cycles theme, 2026-12-02 | yes | manual smoke (launch ok); no push per user request |
| P1.5 | DONE | d0da8801cf14d7963103a5404de2dde7fc8191c3 | 6/6 (keel_theme) | build ok; app has C=edit background.primary live, S=save to ~/.config/keel/edited-theme.json; fmt/clippy/test green, 2026-12-02 | yes | foundation; manual smoke limited (no interactive click in automation) |
| P2.1 | DONE | da9e5a20f5c99763e91f965b123b9f828779b6da | 2/2 (keel_actions) | `cargo test -p keel_actions` 2 passed; registry loads 342 reference action IDs (>=200), 2026-12-02 | yes | action IDs extracted from reference ActionId files + keymaps |
| P2.2 | DONE | 6839efd90c0d908ee7dfc9eecfaa184fd93d6799 | 5/5 (keel_keymap) | `cargo test -p keel_keymap` 5 passed (resolve_chord single/chord/platform/conflict + bundled load), 2026-12-02 | yes | fleet+intellij keymaps imported |
| P2.3 | DONE | 6d69a69f8a97897fc4be4bceb3c7d589c790bd67 | 6/6 (keel_theme) | build ok; app loads JetBrains Mono, renders folder/file SVG icons; smoke run 4s no crash, 2026-12-02 | yes | 21 font files, 944 icons imported |
