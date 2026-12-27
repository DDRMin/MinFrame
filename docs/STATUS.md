# MinFrame 0.1.0-dev · Phase 2 · 2026-12-27

Working Windows 11 x64 technical player. Read [rendering](RENDERING.md), [measurements](BENCHMARKING.md), [reproduction steps](DEVELOPMENT.md) and [open work](ROADMAP.md). Native binaries and generated fixtures stay outside Git.

## Completed

- Retained the Rust 2024 workspace, x64 guards, verified loader and idle COM handoff. Added IsWow64Process2, the Windows compatibility manifest, monitor-aware target policy, DXGI device/chain checks and bounded whole-session recreation. See [ADR 003](decisions/003-monitor-and-recovery.md).
- Playback supports multiple local arguments sequentially, pause/resume, volume, relative seeking, speed in quarter steps, fullscreen and window resizing. Keyboard seeks are asynchronous with one outstanding request. Drain through MPV_EVENT_NONE after EOF to avoid losing the next file's notification. Only dispatch MinFrame timers for its own HWND.
- Press I for one diagnostic snapshot. --diagnostics adds runtime capability/stream reports, one-second playback and DXGI count samples. Normal playback has no diagnostic timer. Ctrl-free keyboard shortcuts are listed in [README](../README.md).
- Added FFmpeg fixture generation, FFprobe assertions, desktop playback, simulated keyboard and recovery scripts, per-process measurements, comparison helpers and [saved evidence](../benchmarks/2026-12-27/summary.csv).

## Verified locally

The unchanged baseline first passed 8 tests, both builds and the release smoke. The updated release passed rustfmt, cargo check, Clippy with warnings denied, 11 tests and both MSVC x64 builds. The player reported AMD64 without WOW64. Process snapshots checked x64 module headers. No hosted CI run was performed. This checkout began Phase 2 one commit ahead of origin/main with the workflow local.

- Ten generated clips played sequentially. H.264 High, HEVC Main and Main 10, VP9 and AV1 used native D3D11VA. FFV1 and the two lossless H.264 ramps used software fallback. WASAPI opened for all ten. Zero reported VO and decoder drops in that matrix. [Per-stream results](../benchmarks/2026-12-27/matrix.csv).
- HDR was off. PQ and HLG input resulted in a reported BT.709 gamma 2.2 target. The 10-bit flip chain logged successful RGB_FULL_G22_NONE_P709 configuration. No physical colour or HDR-on validation.
- Four independent transport tests including one forced rebuild, the original 720p smoke, a Win32 key/close test and eight consecutive VP9 plays completed. The key test rebuilt a paused session near five seconds and resumed it. A deliberate rebuild exercises the normal teardown path, not a driver reset.
- Short matched AVC trials ran on AC against standalone mpv at the same mpv revision. Retained post-EOF working set exceeded the 100 MiB stretch goal. See [benchmark caveats](BENCHMARKING.md).

## Known issues and release blockers

1. mpv still logs an output-information error because the composition chain lacks an HWND. The host independently maps its HWND to DXGI and supplies settings. Verify HDR-on, target luminance, display moves, DPI, suspend and actual GPU removal. No calibrated black-level, Dolby Vision or HDR claim.
2. The lossless patterns trigger noisy D3D11/DXVA2 and missing CUDA diagnostics before software fallback. Some Matroska seeks log an index warning. The tested seeks reached the requested positions. Investigate these before treating all warning output as actionable failures.
3. Recovery is bounded and depends on detectable events. A silent GPU stall may require R or reopening. Modal sizing can defer dispatch. Ordinary close and EOF work, long-term stability, leak freedom and sustained 4K60 are unproven. A/V values are engine samples on silent tracks.
4. Intel and older baseline CPUs, true cold launch, watts, scan-out intervals and third-party renderer comparisons remain open. Hardware and settings were left unchanged. No installed profiler or missing Linux implementation blocks local Windows compilation.
5. Preserve target/audit. Distribution is blocked on [licensing and replacement review](DEPENDENCIES.md). No final UI, installer, services or automation were added. Next prioritize [manual display validation](RENDERING.md#manual-display-checks), timing traces and retained memory analysis.
