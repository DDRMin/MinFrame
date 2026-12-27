# Playback measurements

## Local smoke observations · 2026-12-27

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
