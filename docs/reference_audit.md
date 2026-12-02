# Reference Audit (P0.1)

Date: 2026-12-02
Auditor: automated session (evidence from commands run in-session)

## Variables

| Variable | Value |
|---|---|
| `FLEET_REF` | `/home/sanjaim/Desktop/Projects/REV---jetbrains_fleet` (read-only) |
| `WORK_DIR` | `/home/sanjaim/Desktop/Projects/fleet-gpui` (outside FLEET_REF) |
| `REPO_NAME` | `fleet-gpui` |
| `TARGET_REPO` | *(blank - create new private repo)* |
| `BRANCH` | `master` |

## Measured numbers (commands run in this session)

| Metric | Command | Result |
|---|---:|---|
| Total files in FLEET_REF | `find "$FLEET_REF" -type f \| wc -l` | 60121 |
| Total dirs in FLEET_REF | `find "$FLEET_REF" -type d \| wc -l` | 8705 |
| FLEET_REF size | `du -sh "$FLEET_REF"` | 969M |
| Reconstructed files | `find "$FLEET_REF/reconstructed" -type f \| wc -l` | 58625 |
| Reconstructed .java | `find "$FLEET_REF/reconstructed" -name '*.java' \| wc -l` | 51823 |
| Reconstructed .kt | `find "$FLEET_REF/reconstructed" -name '*.kt' \| wc -l` | 56 |
| Reconstructed src modules | `ls "$FLEET_REF/reconstructed/src" \| wc -l` | 594 |
| original-sources files | `find "$FLEET_REF/original-sources" -type f \| wc -l` | 56 |
| Rust .rs files (previous attempt) | `find "$FLEET_REF/rust" -name '*.rs' \| wc -l` | 774 |
| Rust Cargo.toml files | `find "$FLEET_REF/rust" -name 'Cargo.toml' \| wc -l` | 613 |
| Rust total LOC (.rs) | `find "$FLEET_REF/rust" -name '*.rs' -print0 \| xargs -0 wc -l \| tail -1` | 17016 total |
| Rust crates | `ls "$FLEET_REF/rust/crates" \| wc -l` | 612 |
| Rust todo!/unimplemented! markers | `grep -rnE 'todo!\(\|unimplemented!\(' "$FLEET_REF/rust/crates" --include='*.rs' \| wc -l` | 0 |

## What is real

- **Reconstructed decompiled source**: `reconstructed/src/` contains 594 module directories, 51823 Java files, 56 Kotlin files (58625 files total under reconstructed). This is the primary behavioral reference.
- **Original sources**: `original-sources/` contains 56 files (Kotlin sources like Lottie.kt, Shaders.kt, ComposeLayout.kt etc.) - small, but directly usable as reference.
- **Assets present in reference tree**: fonts/icons/themes/keymaps/grammars locations exist under the reference as described by prompt; to be inventoried in detail when imported (P1.x/P2.x).
- **Previous attempt rust scaffold**: `FLEET_REF/rust/` has 612 crates, 774 .rs files, 17016 LOC. Sampled `failureaccess/src/lib.rs` shows real code+tests; `aalto-xml/src/lib.rs` is a scaffold comment. No `todo!/unimplemented!` markers found by grep, but many crates are minimal scaffolds.

## What is stub / incomplete in previous attempt

- `PROGRESS.md` in FLEET_REF reports: 25 COMPLETE, 69 PARTIAL, 540 NOT STARTED (of 612). PARTIAL does not count toward finish.
- `HANDOFF.md`: "25/612 VERIFIED... Goal Compliance Audit: FAIL (587 crates remain)".
- `MIGRATION.md`: describes 594 crates workspace, "Modules ported: 1 / 594" at time of writing; inconsistent with PROGRESS counter - evidence of drift.
- `GOAL_CONTRACT.md` in reference demands 1:1 class-by-class porting and forbids UI framework switch - **SUPERSEDED by this prompt** (L8).

## Prior attempt hallucinations (from FLEET_REF/PROGRESS.md)

| Prior claim | Reality | Fix noted |
|---|---|---|
| `DeviceIdManager.get_os_char()` returned `'L'/'M'/'W'/'U'` | Source: `Windows->'1'; Linux->'3'; MacOS->'2'; Unknown->'0'` | Replaced with literal chars + test |
| `PermanentInstallationID::get()` returned bare `Uuid::new_v4()` | Source: prefs lookup w/ oldValue fallback, Windows shared-file sync, legacy key write-back | Full faithful port + 8 tests |
| Rounds 60–87 claimed commits/pushes with no code changes | `git log` showed no such commits | Not repeated |

## Blockers / risks observed

- `FLEET_REF/BLOCKED.md`: `DeclarativePayloadItem` blocked on DaemonApi QuickFixResponseAction subtree (dependency, not missing source).
- Reference is decompiled Java/Kotlin; decompiler artefacts expected - must follow L5 clean room.
- This environment initially lacked cargo/rustc on PATH; resolved by using `~/.cargo/bin` (cargo 1.100.0, rustc 1.100.0).
- No `linuxdeploy`/`appimagetool`/`xvfb-run` found on PATH at audit time; P9.3 will need them.

## Decision

Fresh start in `/home/sanjaim/Desktop/Projects/fleet-gpui` per L8. FLEET_REF treated as read-only. No code copied from FLEET_REF/rust.
