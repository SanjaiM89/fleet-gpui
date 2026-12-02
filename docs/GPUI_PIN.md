# GPUI Pin (P0.4)

## Pinned revision

- Repository: `https://github.com/zed-industries/zed`
- Commit: `2a1fed50ce8dc9e662fd0035ec577481f90fba25`
- Commit date: `2026-12-02T03:11:49Z`
- Commit message: `Optimize Windows time formatting (#67733)`
- Pinned on: 2026-12-02

## Commands used

```bash
# Resolve latest main commit
gh api repos/zed-industries/zed/commits/main --jq '{sha: .sha, date: .commit.committer.date, message: .commit.message | split("\n")[0]}'

# Clone local reference (not vendored)
git clone --depth 1 https://github.com/zed-industries/zed.git /home/sanjaim/Desktop/Projects/zed-ref
git -C /home/sanjaim/Desktop/Projects/zed-ref rev-parse HEAD
# 2a1fed50ce8dc9e662fd0035ec577481f90fba25

# Build GPUI example (linux). libxkbcommon-x11-dev package not installed;
# runtime .so.0 present, created local unversioned symlink for linker.
mkdir -p /tmp/opencode/libs
ln -sf /usr/lib/x86_64-linux-gnu/libxkbcommon-x11.so.0 /tmp/opencode/libs/libxkbcommon-x11.so
cd /home/sanjaim/Desktop/Projects/zed-ref
RUSTFLAGS="-L native=/tmp/opencode/libs" cargo build -p gpui --example hello_world
```

## Build result (last ~15 lines)

```text
   Compiling resvg v0.49.0
   Compiling calloop-wayland-source v0.4.1
   Compiling lyon_extra v1.1.0
   Compiling cosmic-text v0.19.0
   Compiling zed-xim v0.4.0-zed (https://github.com/zed-industries/xim-rs.git?rev=16f35a2c881b815a2b6cdfd6687988e84f8447d8#16f35a2c)
   Compiling wgpu-core-deps-linux-android-bsd v30.0.0 (https://github.com/gfx-rs/wgpu?rev=40f4aac8ab1a6c7830f869a4eefd643322a897d5#40f4aac8)
   Compiling atspi-common v0.13.0
   Compiling ashpd v0.13.5
   Compiling notify-rust v4.18.0
   Compiling oo7 v0.6.0 (https://github.com/zed-industries/oo7?rev=731c1215edb6905876c6137ab300428c7b8d7c13#731c1215)
   Compiling atspi-proxies v0.13.0
   Compiling accesskit_atspi_common v0.19.1
   Compiling atspi v0.29.0
   Compiling accesskit_unix v0.22.1
   Compiling gpui_wgpu v0.1.0 (/home/sanjaim/Desktop/Projects/zed-ref/crates/gpui_wgpu)
   Compiling gpui_linux v0.1.0 (/home/sanjaim/Desktop/Projects/zed-ref/crates/gpui_linux)
   Compiling gpui_platform v0.1.0 (/home/sanjaim/Desktop/Projects/zed-ref/crates/gpui_platform)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 33s
```

## Cargo.toml pin (to apply in P0.5)

Use git dependency pinned to full SHA:

```toml
gpui = { git = "https://github.com/zed-industries/zed", rev = "2a1fed50ce8dc9e662fd0035ec577481f90fba25", package = "gpui" }
```

(Confirm package/path as needed when workspace is bootstrapped; GPUI lives in `crates/gpui` in Zed repo.)
