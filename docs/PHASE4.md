# Phase 4 · Native UI framework

[Architecture](UI-ARCHITECTURE.md) · [ADR 004](decisions/004-overlay.md) · [Research](UI-RESEARCH.md) · [Accessibility](ACCESSIBILITY.md) · [Phase 5](PHASE5.md)

## Scope

The MSVC x64 release runs without file arguments and opens a local file, folder or drop. It exposes loading with Cancel after a delay, playback, pause, error/retry and interactive replay. CLI playlists still exit after the last EOF. The pinned engine is required even for an empty launch. For current controls see [Shortcuts](SHORTCUTS.md). See [controls](APPEARANCE.md). Desktop session initialization, directory scans, some property and track changes, frame saving and preference writes still run on the UI thread. Slow storage or device startup can block interaction.

The release keeps the independent opaque video path, adds native UI surfaces and composes regional SDR glass. There is no per-frame callback to redraw controls. A blocking message pump handles input, libmpv wakeups, visual invalidations and scoped timers. See [rendering](GLASS-RENDERING.md) and [resource costs](PHASE5.md).

## Source map

| Area | Changes |
| --- | --- |
| [Shared model](../crates/player-core/src/ui/) | mod, layout, liquid, settings, appearance, menus and deterministic tests. Registered in lib.rs and enabled TOML writes in the core manifest. |
| [Windows](../apps/windows/src/) | main accepts idle launch. desktop.rs owns session transitions. desktop/window.rs integrates chrome and UIA. frontend and frontend/actions dispatch input and menus. shell handles files and preferences. access exposes accessible controls. overlay, glass, drawing and drawing/widgets implement native composition. |
| [Playback](../crates/mpv-backend/src/ffi.rs) | Narrow property reads, asynchronous coalesced seek, track/device selection, mute and frame export. Same verified library. |
| [Build](../apps/windows/Cargo.toml) | Enabled Windows bindings and recorded direct dependencies in Cargo.lock. No new external runtime. |
| [Verification](../scripts/) | ui_test, ui_capture, ui_dialogs, ui_latency, ui_bench, ui_stimulus and ui_summary. Extended soak and timing for isolated UI trials. [UIA client](../apps/windows/tests/accessibility.rs). |
| Continuity | AGENTS, README, architecture, status, requirements, rendering, roadmap, dependencies, environment, benchmarking, new UI guides, [screenshots and evidence](../benchmarks/ui/). The pre-existing Phase 3 working tree and ignored audit inputs were retained. |

## Repeat on an interactive desktop

Run the [Phase 3 fixture procedure](PHASE3.md) first. Use the same approved SDK. The UI tests isolate preferences and target only their own child windows. The mouse coordinates assume this machine's 1096×616 native or 1096×668 custom client at 175%. Allow a clear desktop for screenshots. Use --no-capture with ui_test.py when obscured. Inspect every capture before sharing.

```powershell
.\scripts\build.ps1
.\scripts\stage.ps1
python scripts/verify-engine.py
python scripts/test_qualification.py
python scripts/media.py --verify-only
python scripts/ui_test.py
python scripts/ui_dialogs.py
cargo test --locked -p minframe --test accessibility -- --ignored
$prior = $env:LOCALAPPDATA
try {
    $env:LOCALAPPDATA = (New-Item -ItemType Directory -Force "target/ui-regression-$PID").FullName
    python scripts/validate.py
    python scripts/validate.py --controls
    python scripts/keys.py
    .\scripts\smoke.ps1
    .\scripts\soak.ps1 -Cycles 2 -Label ui-stress
} finally {
    $env:LOCALAPPDATA = $prior
}
```

## Results · Windows 11 · 2026-12-28

- The original Phase 3 working tree passed the gate with 13 tests. The new code passed formatting, locked workspace check, Clippy across all targets with warnings denied, 23 Rust tests, debug and release, and AMD64 PE32+ checks for both executables and staged libraries. The archive, header and library checks, FFprobe verification and three offline Python tests passed.
- The [ten-source matrix](../benchmarks/ui/matrix.csv) reached EOF through gpu-next and WASAPI with zero reported renderer or decoder drops. Seven sources used D3D11VA. The full and limited range AVC charts and FFV1 ran in software. HDR10 and HLG mapped to BT.709 on SDR. The upstream swap-chain output query error still precedes successful SDR configuration. See [display qualification](DISPLAY-QUALIFICATION.md).
- [Four VP9 transport checks](../benchmarks/ui/controls.txt) confirmed seek restarts in 52.854, 51.897, 50.579 and 81.287 ms, the last with forced recreation. The keyboard test restored a paused seek at 5.088 s. The 720p30 smoke confirmed resized presentation, seek and EOF. A [two-cycle mixed stress run](../benchmarks/ui/stress.csv) reached all twelve EOFs with D3D11VA and zero reported drops. Subtitle menu events occurred during stress. Treat this as an interaction run.
- The capture guard rejected two obscured attempts. Once the desktop cleared, the ten-launch release suite recorded [14 client captures](../benchmarks/ui/screenshots/) including [F9 recovery](../benchmarks/ui/screenshots/recovered.png). All ten launches passed with and without capture, including corrupt preferences, theme persistence, menus, pause, drag seek, narrow window, fullscreen, recovery, auto-hide and F9. Separate native dialog tests exercised file open, second audio track command, two frame saves, Stop, preset save, rename, export, import, reapply and close. FFprobe confirmed two 1920×1080 PNGs. The [extended dialog test](../benchmarks/ui/dialogs.txt) paused at 1.126 s inside the synthetic cue. The [video preview](../benchmarks/ui/screenshots/video.png) and [subtitle preview](../benchmarks/ui/screenshots/subtitles.png) show the same frame, with the cue only in the latter. Both 768-pixel-wide previews are scaled from frame exports and exclude glass and controls.
- The separate accessibility test read control names, set Seek to 40%, invoked Pause and observed Play. An audio underrun occurred during one UI Automation run and again during the Compact portrait capture. A previous hide/recover log also showed an underrun and four renderer drops. [Four additional ordinary plays](../benchmarks/ui/repeat.txt) completed without those symptoms. The synthetic audio is silent. Investigate scheduling and audible sync before signing off.

## Manual qualification still required

1. Use real dark and bright film, grain, text, long Unicode names, active subtitles and multiple audio devices. Compare a saved frame with and without a visible cue. Inspect mask halos, tint contrast and movement while playing and scrubbing.
2. Exercise monitor hotplug, maximized restore, Snap Layouts, Win+Arrow, taskbar, custom title buttons, disconnected placement, DPI changes at 100–200%, suspend and device removal. Verify session state and watch for lost track/device overrides.
3. Test Narrator and NVDA, focus restoration, contrast palettes, Windows accent and transparency notifications, keyboard-only ordering, the color picker, cancellation and confirmed deletion of a disposable preset.
4. Follow the [HDR and OLED procedure](DISPLAY-QUALIFICATION.md). Include Intel and hybrid GPUs. Measure DWM, panel luminance, power, input-to-display latency and 120 Hz animation cadence on hardware. Keep live PQ blur disabled pending qualification.
