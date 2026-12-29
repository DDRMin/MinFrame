# MinFrame engineering rules

MinFrame by DDRMin is a standalone native media player for Windows 11. The executable is `minframe.exe`. Preserve playback fidelity, efficiency, responsive UI, reliability, security and maintainability together. Start with [status](docs/STATUS.md), [architecture](docs/ARCHITECTURE.md) and the decision records before changing code.

## Non-negotiable architecture

- Native **x86-64 only**. The exclusive Windows development and release target is `x86_64-pc-windows-msvc`. Never develop, build, package or distribute 32-bit variants. Do not substitute Windows GNU, ARM or emulation. Future Linux work starts with `x86_64-unknown-linux-gnu`. Keep the shared core portable. No Linux frontend or renderer commitment until Wayland embedding and HDR are investigated.
- Keep the workspace default, target guards, build scripts, CI and any future CD packaging explicitly x64. Check every executable and bundled native dependency, including libmpv, as AMD64 PE32+ before distribution. Verify architecture and approved identity of **every bundled native library before loading it**. Any future Linux loader must check ELF64 and EM_X86_64. Reject stale, wrong-machine and unreviewed files with actionable errors.
- Support Intel and AMD x64 on the common baseline. No global `target-cpu=native`, CPU vendor assumptions, v3/v4 binaries or mandatory AVX2, AVX-512 or other advanced ISAs. Only add measured optimizations. Use runtime feature detection for each required feature (including specific AVX-512 subsets), isolated target-feature functions and an equivalent baseline fallback. Check dependency build flags as well. A PE header alone cannot prove the ISA baseline.
- Use stable Rust 2024 and a Cargo workspace. Keep lifecycle, commands, events, configuration and profiles independent of Win32 and graphics APIs. Keep the playback engine independent of UI. Use narrow typed interfaces and acyclic dependencies. Add crates only for useful boundaries.
- Use in-process libmpv C API, FFmpeg, libplacebo and libass. No external player process or custom decoders, demuxers or subtitle engines. Windows uses windows-rs, Win32, D3D11, DXGI, DirectComposition and WASAPI through mpv. Future UI uses Direct2D, DirectWrite and HLSL where necessary, SMTC and UI Automation.
- Obtain explicit approval and document justification before introducing Electron, WebViews, Tauri, JS/TS runtimes, .NET, WinUI 3, Qt, GTK, unnecessary async runtimes, mandatory services, cloud dependencies, telemetry, advertising or accounts.

## Engineering and trust boundaries

- Inspect existing files first. Preserve user work including the ignored `target/audit` inputs. Avoid wholesale cargo clean here. No system installs, administrator changes, driver changes, publication or pushing without approval.
- Use small idiomatic modules, explicit errors, structured diagnostics and documented public contracts. Keep unsafe code inside reviewed platform/FFI boundaries. Explain ownership, pointer validity, concurrency, callbacks and shutdown order. Use RAII and avoid recoverable unwraps, global mutable state, raw pointer leakage and warning suppression.
- Treat all media as untrusted. Use literal local file arguments, no media-supplied scripts or commands, external mpv config, uncontrolled plugins or PATH DLL lookup. Verify upstream source, archive hashes, exports, headers, runtime API, options and transitive dependencies on updates. Use trusted install directories. Never commit secrets, personal paths, generated clips or native binaries.
- License and redistribution await DDRMin review. Keep an inventory, notices and source/relinking analysis. Never publish an installer or third-party binaries before review.
- Prefer blocked event waits, bounded queues, coalesced changes, lazy work and reusable resources. No permanent polling, busy waiting, redundant threads, full video redraw for controls or routine GPU readback. Allow GPU copies for correctness. Avoid forced zero-copy. Measure before optimizing.
- Preserve bit depth, range, blacks, colour conversion, grain, detail, pacing and sync in every profile. No default sharpening, saturation, brightness or interpolation tricks. Validate HDR10, HLG, tone mapping, SDR and HDR on/off on real displays before claims. Dolby Vision metadata processing does not establish certification.
- Balanced is default. Performance spends spare GPU budget on quality. Battery Saver reduces scaling and optional effects, blur, motion, thumbnails and background work without downres or reduced precision. No adaptive switching without evidence.
- Build the video path first. Support OLED black, borderless viewing, keyboard access, DPI scaling, restrained floating controls, auto-hide, reduced motion and inexpensive local glass. Avoid full-screen blur and redraws when static.

## Native UI continuity

Read [ADR 004](docs/decisions/004-overlay.md) and [UI architecture](docs/UI-ARCHITECTURE.md) before changing composition or input. Preserve fixed keyboard recovery, bounded inert appearance presets, independent video-only screenshots and a real motion-off path. Profile hidden, opaque and glass states separately. Keep desktop tests isolated from user settings and preserve the Phase 3 reference data.

Read [ADR 005](docs/decisions/005-shortcuts.md) and [Shortcuts](docs/SHORTCUTS.md) before changing commands. Keep stable IDs and context precedence in player-core. Reserve F9 and Shift+F9 for recovery, preserve explicit unassignments and derive shortcut hints from the active profile. Keep libmpv bindings off. Test live edits with isolated preferences and target only the test player during desktop input.

## Verification and continuity

Run `scripts/environment.ps1` when the toolchain changes and `scripts/build.ps1` after changes. Require rustfmt, workspace check, Clippy across all targets with warnings denied, tests, debug and release builds and PE checks. Keep hardware tests separate. Run `scripts/smoke.ps1` for playback changes where possible. Test command validation, state transitions, configs, discovery, malformed or incompatible DLLs, cleanup and error paths. Record actual conditions, regressions, untested cases and blockers in docs/STATUS.md. Keep docs/DEPENDENCIES.md, docs/ENVIRONMENT.md and docs/BENCHMARKING.md current. Document significant choices, evidence and alternatives in docs/decisions before superseding an ADR. Never report unrun tests or estimated benchmarks as verified.
