# Playback measurements

## Private native comparison

See [r1 measurements](SDK-QUALIFICATION.md#paired-playback) and [repeat procedure](SDK-QUALIFICATION.md#recheck-on-the-radeon-and-oled). The A/B script creates fresh target/sdk-ab-* directories. It verifies the player and libraries, uses isolated preferences and removes its temporary user approval. Run the desktop suite separately. Reject invalid PDH counter percentages. Keep player drop counts distinct from ETW visibility and physical display behavior.

## Start screen

With the staged release and synthetic `target/media/avc.mkv`, run `python scripts/ui_start.py` on an interactive Windows desktop. It uses an isolated player profile, checks the filename and loading order, and exercises the native dialog, cancellation, [file and folder drop messages](https://learn.microsoft.com/en-us/windows/win32/shell/wm-dropfiles) and retry after an empty folder. This is a functional check. Measure ripple pacing separately on slow loads. The restart log's `open_ms` excludes selection and folder traversal.

## Packaged launches · 2026-12-30

The installed and portable binaries were byte-identical. On the 175% SDR desktop the installed and portable AVC/AAC smoke trials both reported 217 presents and zero renderer and decoder drops to EOF. The first restart in each of those new directories took over three seconds. Existing output and index warnings appeared.

Six alternating pairs used `scripts/startup.py`'s trial function on the workspace release and a fresh portable extraction with identical player digests, isolated LocalAppData and the same synthetic AVC MKV. The workspace copy went first on odd pairs. Elapsed milliseconds to first playback restart were 1079, 698, 790, 770, 715, 728 for the workspace and 4136, 742, 879, 817, 649, 710 for portable. Medians were 749 and 779.5 ms. These small samples mix initial and repeated starts. The slow first portable start needs follow-up. No causal attribution, sustained power, memory or GPU comparison is established.

Record whether Explorer has created the taskbar button during hidden and minimized comparisons. The earlier UI measurements predate taskbar progress. With `--diagnostics`, `event=taskbar` records accepted shell updates, including resets. See [clock behavior](UI-ARCHITECTURE.md#windows-taskbar).

Single-video launches now include a bounded sibling scan when the filename suggests a series. Use a dedicated folder with one fixture for isolated startup measurements. Smoke, recovery, idle and memory probes keep their exact input list. The series scenario in `python scripts/ui_test.py --no-capture` uses isolated copies of the synthetic AVC clip to check startup selection and automatic advancement.

## Shortcut verification

Run the x64 build gate and stage the reviewed engine. With the synthetic AVC fixture available, run `python scripts/ui_shortcuts.py` on an unobscured interactive desktop. It uses disposable LOCALAPPDATA, a generated one-keyframe-per-second clip and a foreground-checked SendInput sequence. It may activate the test caption with a click and restores the cursor. Leave the desktop free during the run. A lost foreground or obstructed capture aborts the test. Inspect `target/bench/shortcut-list.png`, `shortcut-record.png` and `shortcut-conflict.png`. Check `ui-shortcuts*.log` for control errors.

Run `python scripts/keys.py`, `python scripts/ui_test.py --no-capture`, `python scripts/ui_dialogs.py`, the ignored accessibility test and `scripts/smoke.ps1`. The reconstruction and sample messages in diagnostic tests are private WM_APP events. Use `python scripts/ui_latency.py` to measure menu dispatch through commit during 4K60. Its timings exclude composition and scanout. Compare dropped frames independently. Do not infer idle CPU or power changes from dispatch times.

## Wide controls

The fullscreen controls scenario in `python scripts/ui_test.py --no-capture` checks both bottom corners, a one-pixel crossing, reversal, pause, shortcut timeout and windowed return. Compare `event=subtitle_position` with the UI reports. Input deactivates immediately and the position returns after exit cleanup. The bar preference scenario selects Always show through F5, checks the saved index and waits past the hide delay in both modes with motion off. Separately inspect two-line SRT and ASS dialogue above the Wide bar at narrow, wide and tall window sizes.

The timeline scenario in `python scripts/ui_test.py --no-capture` pauses at the edge of the play/pause button, drags to three targets in quick succession and clicks backward during playback. Compare `timeline` in the first UI report after each button release with the later restart position in `target/bench/ui-timeline.log`. The fraction comes from the laid-out slider. This check excludes desktop scanout.

Run `scripts/ui_bench.ps1 -Wide -Runs 2` and `python scripts/ui_summary.py --wide` after generating the AVC fixture. The comparison uses two visible runs per material in reverse order on the second pass. Both use Wide, the custom title bar, 100% UI scale and isolated settings. The report includes the saved preui1 and preui2 reference trials from Phase 3. Those trials used an earlier build, a shorter client area and native chrome. Only the two Wide rows share the same geometry. Process counters exclude the compositor. See [the results](PHASE5.md#wide-controls) and [the matrix](../benchmarks/ui/wide-matrix.csv).

## Liquid visual revision

The following measurements predate the revised Liquid control layout, tint, blur radius and settings preview. Repeat the comparisons before drawing new performance conclusions. For a matched baseline pass explicit settings for material, title mode, timeout and visibility.

## Phases 4 and 5 · 2026-12-28

See [playback and UI regression commands](PHASE4.md), [counter methodology and interpretation](PHASE5.md) and [recorded samples](../benchmarks/ui/). Separate startup, transition and steady playback measurements. Use isolated preferences for reproducible UI runs. Report compositor cost and power separately when instrumented.

## Phase 3 · 2026-12-27

[Reproduction, memory, 4K60 stress and PresentMon](PHASE3.md) and [display matrix and OLED checks](DISPLAY-QUALIFICATION.md). The older figures below are retained as a reference.

## Phase 2 · 2026-12-27

Tested the native Windows x64 release on the [Radeon 860M system](ENVIRONMENT.md), 2880×1800 at 120 Hz, HDR disabled. [Startup and playback events](../benchmarks/2026-12-27/events.txt) include the upstream output-query error and subsequent successful SDR colour configuration. See [rendering](RENDERING.md) for interpretation.

### Reproduce

Run PowerShell 7 from the project root on an interactive desktop after staging the release DLL. The scripts use local Python 3, FFmpeg, FFprobe and PowerShell counters. Nothing changes driver or HDR settings.

```powershell
.\scripts\build.ps1
.\scripts\stage.ps1
python scripts/media.py
python scripts/media.py --verify-only
python scripts/validate.py
python scripts/validate.py --controls
python scripts/keys.py
.\scripts\smoke.ps1
.\scripts\cycles.ps1 -Count 8
.\scripts\benchmark.ps1 -Runs 3
python scripts/summarize.py
```

Generated clips and per-stream FFprobe JSON are in target/media. The generator replaces only its named fixtures. Pass case names to regenerate a subset. AVC uses 10 s of 1920×1080 testsrc2 at 24000/1001, silent stereo AAC in two tracks and an SRT cue. The other nine cases use 4 s each with one silent track. HEVC covers 1080p24 Main 10, 4K25 Main, 4K30 synthetic HDR10 and 1080p50 HLG. Also included are 4K24 SVT-AV1, 720p60 VP9, 960×720 full/limited lossless AVC near-black steps and neutral gradients, and 640×360 FFV1. FFprobe checks rate, size, sampling, range, transfer, matrix, primaries, tracks, duration and HDR10 frame side data. Different encoder builds can change the byte hashes. PQ and HLG tags on synthetic images are decoder and metadata tests only.

The matrix runner opens all ten clips in sequence and requires named streams, active gpu-next, WASAPI and advancing presents. Inspect its CSV for fallback, drops and colour results even on exit 0. The separate controls test checks a 1 s seek, pause/volume, speed 1.25× then 1×, fullscreen calls and resized DXGI surface. Its fourth trial forces recreation. The key script posts Win32 messages exclusively to the child MinFrame window. It seeks while paused, requests a reset, resumes and sends WM_CLOSE. The repeat script reopens VP9 in the same process.

Raw local logs, module lists and CSV files go to target/bench. Copy evidence before rerunning because matching names are reused. The checked-in [matrix](../benchmarks/2026-12-27/matrix.csv), [process samples](../benchmarks/2026-12-27/samples.csv), [summary](../benchmarks/2026-12-27/summary.csv), [repeat measurements](../benchmarks/2026-12-27/repeat.csv) and selected diagnostic events exclude binaries and personal paths.

### Matched AVC trials

With the [pinned standalone files](DEPENDENCIES.md#standalone-comparison-only) extracted under target/phase2/standalone, run `scripts/benchmark.ps1 -Runs 3 -Compare` then `python scripts/summarize.py`. Use an SDR desktop for this comparison. Three launches of each player alternated order by pair. AC was connected at start and finish. Other desktop activity and thermals were uncontrolled. Both used the same AVC MKV (SHA-256 d4e07302489af84f2b1e90b52d52cc26903e9dab5db03a3d3d131215aff05efc), D3D11VA, gpu-next, WASAPI, spline36/bicubic, no debanding, RGB10A2 and an SDR BT.709 target. MinFrame used a measured 1096×616 client area. Standalone requested that geometry with its own HWND. Its exact client area was not independently measured. Both reported native decoding. Standalone and libmpv differ in packaging, compiler, FFmpeg revision and presentation host. Results cannot isolate frontend overhead or establish a winner.

| Process and phase | Samples | CPU % | Private MiB | Working set MiB | GPU codec % | GPU 3D % | GPU copy % |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| MinFrame playing | 18 | 0.391 | 204.83 | 201.47 | 6.99 | 2.20 | 0.00 |
| Standalone mpv playing | 18 | 0.405 | 205.80 | 210.65 | 7.03 | 2.28 | 0.00 |
| MinFrame post-EOF | 9 | 0.000 | 184.87 | 179.75 | 0.00 | 0.00 | 0.00 |

Values are arithmetic means of samples from intervals beginning after 2 s and ending before 9.75 s. CPU uses process CPU time divided by wall time and 16 logical processors. GPU values sum per-PID Windows GPU Engine utilization by engine type. AMD names the shared engine Video Codec Engine. A separate VideoDecode counter was unavailable. Zero observed copy activity cannot rule out copies on other engines. DWM is excluded. Idle starts at least 1.5 s after detecting EOF during a 5.5 s test-only hold. Zero CPU means below the observed counter resolution. The 100 MiB stretch goal was missed. No wattage, isolated cold launch, compositor latency or precise frame interval trace was available.

MinFrame desktop initialization to first restart took 488, 526 and 440 ms (median 488 ms). The file-open component took 245, 313 and 220 ms. These are repeated launches with uncontrolled caches. The process trials preceded the final keyboard-only asynchronous seek and HDR-target guard. The final release ran the control, matrix and eight-cycle checks below.

### Timing and lifecycle

- Zero observed VO and decoder drops across the final ten-file matrix. The largest absolute engine A/V sample was 0.134 ms. Silent audio and sparse samples do not verify speaker/display lip sync. The 23.976 and 60 fps cases averaged 41.773 and 16.687 ms between counted presents. Mean intervals use elapsed time divided by the GetLastPresentCount delta between the first and last 1 Hz samples. They include redraws and measurement uncertainty. The short 30 fps PQ test averaged 35.458 ms. Investigate with a real trace before a pacing claim.
- Four independent VP9 smoke seek submissions to playback restart took 51.334, 56.254, 53.746 and 67.622 ms. The last followed a forced rebuild. A separate paused key seek reached 5.047 s and restored that position through a rebuild. Short input files occasionally triggered a Matroska index warning.
- Eight same-process VP9 cycles reached EOF. Private memory started at 144.06 MiB, rose to about 178 MiB during the second cycle and ended at 180.23 MiB. Handles settled near 1488. There was no crash or runaway trend in this short test. Longer heap, handle and GPU allocation tracing remains necessary.

### Other installed players

For MPC-HC and PotPlayer use `scripts/sample-player.ps1 -Player mpc-hc64` or `-Player PotPlayerMini64` before starting a new matching process with target/media/avc.mkv. Confirm the active renderer (including MPC Video Renderer where applicable), D3D11 native decode, geometry, output, power, subtitles and scaling manually. The helper observes the new process only and does not change its settings. Run three times per configuration and discard unmatched trials. These optional players were discovered but have no measured comparison in this report.

## Archived Phase 1 smoke observations · 2026-12-27

One sequential release run per row on the [audited Ryzen AI 7 350 / Radeon 860M system](ENVIRONMENT.md). Built for baseline Windows x64, 497,152-byte executable excluding the engine. The display report lists 2880×1800 at 120 Hz. Power state, active HDR and thermal state were uncontrolled. Machine runtime detection reported AVX2 and AVX-512F available. This does not test CPUs lacking them.

| Source and profile | Actual hwdec | Audio | First restart (ms) | DXGI presents |
| --- | --- | --- | ---: | ---: |
| 640×360 24 fps FFV1, Balanced | no (software) | none | 539 | 72 |
| 1920×1080 60 fps AVC, Balanced | d3d11va | none | 522 | 301 |
| 1280×720 30 fps AVC, Balanced | d3d11va | WASAPI | 621 | 151 |
| 1280×720 30 fps AVC, Performance | d3d11va | WASAPI | 428 | 152 |
| 1280×720 30 fps AVC, Battery Saver | d3d11va | WASAPI | 406 | 152 |
| 3840×2160 60 fps AVC, Balanced | d3d11va | none | 692 | 242 |

After adding a wakeup when Win32 exits a modal menu or resize loop, the final 497,664-byte release executable repeated the Balanced 720p30 test with D3D11VA, WASAPI, 569 ms to first restart and 150 presents. This rerun did not manually exercise a modal menu.

The timer starts at entry to desktop initialization after CLI and profile handling. It includes window creation, DLL verification, initialization and file opening until the first MPV_EVENT_PLAYBACK_RESTART. This is neither process creation to first visible pixel nor a controlled warm startup test. Do not rank profiles by these samples.

All clips used FFmpeg 9.1 testsrc2. The 720p smoke script generates six seconds of libx264 veryfast yuv420p and silent stereo AAC. The other samples were video only. The FFV1 clip was four seconds, 1080p60 was six seconds at veryfast and 4K60 was five seconds at ultrafast CRF 26. To repeat a custom run generate the file and pass it to minframe.exe with --smoke.

Each run paused, set volume to 35, toggled fullscreen twice, resized, sought forward one second and resumed. The final 876×496 pixel surface matched the resized client area. GetLastPresentCount differences include redraws and omit skipped time. They cannot establish frame delivery, steady 4K playback or absence of drops. Output information lookup failed on every run. No visual colour judgement, audible sync test, idle measurement or power benchmark was performed.

## Repeatable performance work

1. Record revision, compiler, lockfile, DLL hashes, drivers, GPU selection, monitor mode, HDR state, scaling, power source, power mode, battery, thermal state, exact media hash, codec, bitrate, range and mpv options. Fix window size and disable unrelated overlays. Test both AC and battery.
2. Separate cold starts from at least 20 warm launches. Record process start, DLL validation, engine readiness, first restart and first visible present independently. Report median and p95. Sample an empty frontend and a paused session separately for five minutes. Report process CPU normalized to the machine, working set, private bytes and GPU engines.
3. Run repeated uninterrupted 1080p and 4K60 clips on supported codecs, 8/10-bit, SDR and HDR on/off, native and scaled, with controls hidden and visible. Track decoder selection, frame-drop-count, decoder-frame-drop-count, A/V drift, present intervals, GPU copies, CPU, memory and energy. Use WPR/WPA and PresentMon where available. Separate renderer and UI costs. Test resize, monitor changes, device loss, suspend and close during load separately.
4. Compare with standalone mpv at equivalent settings, then MPC-HC and PotPlayer when installed. Match sources, outputs and brightness. Record unavailable metrics instead of extrapolating. Keep raw traces local and redact personal paths.

Goals include idle CPU below 0.5%, stretch goals below 100 MB idle working set and 500 ms warm startup, uninterrupted 1080p and supported 4K60, display-rate UI when needed, and picture quality and power close to equivalent mpv. None is certified by a smoke pass.
