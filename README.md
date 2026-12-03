# Keel

Keel is an experimental native Rust + GPUI desktop IDE, developed as a clean-room porting effort targeting JetBrains Fleet 1.48.261 behavior.

## Status

This repository is under active iteration. Many cards are implemented as foundations with known gaps tracked in [`docs/LEDGER.md`](docs/LEDGER.md). Do not treat any area as complete Fleet parity without checking the ledger evidence and gaps.

## Workspace

- Language: Rust (edition 2024)
- UI framework: GPUI (pinned Zed rev in `Cargo.toml`)
- Product identity: `keel` / `Keel` (no `fleet`/`jetbrains` crate/binary naming in workspace)

## Build

### Linux dependencies

The CI workflow installs the required Linux packages for GPUI builds on Ubuntu 24.04. See [`.github/workflows/ci.yml`](.github/workflows/ci.yml).

### Commands

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace --release
cargo run -p keel
```

Some theme round-trip tests use `FLEET_REF` when available and skip gracefully when it is not set.

## Packaging

An AppImage packaging scaffold is provided:

```bash
./scripts/package-appimage.sh
```

The script prepares an AppDir and produces an AppImage when `appimagetool` or `linuxdeploy` is available. See [`docs/PROVENANCE.md`](docs/PROVENANCE.md) for packaging notes and artifact provenance.

## Documentation

- [`docs/LEDGER.md`](docs/LEDGER.md) - card status, evidence, gaps
- [`docs/MAPPING.md`](docs/MAPPING.md) - reference-to-implementation mapping
- [`docs/PROVENANCE.md`](docs/PROVENANCE.md) - identity, assets, toolchain, packaging provenance
- [`docs/specs/`](docs/specs/) - feature specs

## License

See repository license files as added; third-party dependency licenses remain with their respective owners.
