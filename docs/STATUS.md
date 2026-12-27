# MinFrame 0.1.0-dev · 2026-12-27

A working single-file Windows x64 prototype. The repository contains source and build instructions. Native binaries and generated media stay outside Git. See [file inventory](DEVELOPMENT.md) and [run instructions](../README.md).

## Completed and verified locally

- **A · Audit.** Rust, MSVC link/run, shader compilers, DXDiag, FFmpeg/FFprobe, archive, DLL, C header and live API checked. See [environment](ENVIRONMENT.md).
- **B · Workspace.** Stable Rust 2024, three crates, locked dependencies, compile guards and Windows x64 CI definition. Intel/AMD baseline and runtime feature detection documented in [architecture](ARCHITECTURE.md). See [GitHub Actions](https://github.com/DDRMin/MinFrame/actions/workflows/windows-x64.yml) for hosted checks.
- **C · Engine.** Pinned AMD64 PE32+ DLL, API 2.7, restricted dependency search, private FFI and RAII, typed commands and wake-driven events. Verified missing DLL diagnostic and exit code 1 before staging. No global mpv config or auto-loaded external scripts.
- **D · Desktop prototype.** Local file argument, Win32, gpu-next D3D11 composition, keyboard controls, resize and fullscreen. Current UI is a titled window with keyboard hints. No file picker or polished overlay.
- **E · Validation.** Environment probe and build scripts passed. cargo fmt --all -- --check, cargo check --workspace, cargo clippy --workspace --all-targets -- -D warnings, cargo test --workspace (8 passed), debug build and cargo build --release succeeded. Both binaries and staged DLL verified AMD64 PE32+. The missing, truncated, wrong-machine, wrong-hash and API checks use unit tests or a missing-file launch. No incompatible executable was run.
- All three profiles played synthetic H.264 with D3D11VA and WASAPI. 1080p60 and 4K60 AVC input and software FFV1 also reached EOF. Smoke verified pause/volume/resume readback, a seek restart, fullscreen calls, resize to matching DXGI dimensions, advancing presentations and normal process exit. Automated controls call the same backend and window functions as the keyboard. Physical keys, audible output and visual fidelity remain unchecked. See [measurements](BENCHMARKING.md).

## Limitations and next actions

1. mpv logs **Failed to query swap chain's output information** in composition mode. Playback continues. Monitor colour and luminance, HDR, black levels, wide gamut, multi-monitor and DPI transitions are unverified. Make output detection and real-display validation the next milestone.
2. The [composition decision](decisions/002-composition.md) relies on the pinned idle VO. Detected device invalidation or chain change requires reopening. No automatic recovery, no fallback renderer for unsupported D3D11, and no injected device-loss test. Test long seeks, modal resizing, repeated teardown and shutdown under load.
3. GPU vendor coverage is AMD only. Intel, baseline-only x64 hardware, sustained frame pacing, power and startup targets, reference-player comparisons and leak tracing remain open. No Linux frontend, final controls, accessibility integration, adaptive optimization or packaging yet.
4. The [loader decision](decisions/001-native-loading.md) pins a rolling official archive. Local copies are in ignored target/audit. Protect them from cargo clean. No mandatory local build blocker. Distribution requires [dependency and license review](DEPENDENCIES.md), including compliant replacement of the development DLL pin.
