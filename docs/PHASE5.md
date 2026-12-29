# Phase 5 · Customizable player and live glass

[Settings and schema](APPEARANCE.md) · [Design](DESIGN-SYSTEM.md) · [Materials](GLASS-RENDERING.md) · [Motion](ANIMATIONS.md) · [Test checklist](PHASE4.md)

## Using the player

Launch minframe.exe, drop a file or press Ctrl+O. Right-click or press Menu for playback actions. Use F5 for [settings and shortcuts](SHORTCUTS.md). Choose a category, then click or use Left and Right to change values. The player itself is the preview. Changes persist immediately. F9 restores Auto visibility. Enter toggles fullscreen by default. New installations use Wide, Liquid Glass and a custom title bar. Native and auto-hiding title modes are also available. Earlier measurements and captures are retained for comparison.

Wide, Floating, Classic, Compact and Minimal share the same model, seek preview, chapter markers, cache endpoint when available, volume, tracks, output devices, speed and playlist. The More menu keeps secondary actions reachable. The settings pages cover theme, system or custom accent, transparency, blur, Liquid edge lens, shadow, borders, radius, fonts, order, sizes, independent scales, time format, pointer behavior, shortcuts, visibility, motion, contrast and presets. Battery Saver suppresses live filtering and limits animation. The video profile stays separate.

## Wide controls

[Release capture](../benchmarks/ui/screenshots/wide.png) · [Playback matrix](../benchmarks/ui/wide-matrix.csv) · [Process counters](../benchmarks/ui/wide-summary.csv) · [Samples](../benchmarks/ui/wide-samples.csv) · [Repeat the comparison](BENCHMARKING.md)

Two 10-second AVC plays per material with controls always visible, 1096×668 client, custom title bar, 175% Windows scaling, 120 Hz SDR, Balanced, D3D11VA and WASAPI. The historical Phase 3 reference used a 1096×616 client. Each of the four accepted Wide runs recorded 241 presents and no reported decoder or renderer drops. Discarded trials included a fullscreen toggle, repeated seeks and a menu click. The sampler now rejects interactions and mismatched client sizes for this comparison.

| State | CPU % | Resident MiB | Private MiB | Process 3D % | First restart mean ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| Phase 3 reference | 0.306 | 169.55 | 203.71 | 2.38 | 648.5 |
| Wide Solid | 0.475 | 143.26 | 234.60 | 2.94 | 612 |
| Wide Liquid | 0.434 | 141.84 | 232.10 | 3.09 | 730.5 |

Liquid minus Solid measured -0.042 CPU percentage points, -2.49 MiB private and +0.15 process 3D percentage points. Compared with the earlier Phase 3 reference, Wide Liquid measured +0.128 CPU points and +28.39 MiB private. These short samples exclude DWM and power costs. The earlier reference and uncontrolled background work limit attribution. Repeat with longer steady playback and compositor tracing.

## Liquid visual revision

[Liquid transport](../benchmarks/ui/screenshots/liquid-revision.png) · [Appearance with live video](../benchmarks/ui/screenshots/appearance-revision.png) · [Settings and preview behavior](APPEARANCE.md). See the [current status](STATUS.md) for qualification.

## Observed release UI

![Dark frosted controls over a generated moving test](../benchmarks/ui/screenshots/frosted.png)

| Capture | What to inspect |
| --- | --- |
| [Dark](../benchmarks/ui/screenshots/idle.png), [Light](../benchmarks/ui/screenshots/light.png), [Appearance](../benchmarks/ui/screenshots/appearance.png) | Theme change, focus indicator and opaque idle popup |
| [Liquid A](../benchmarks/ui/screenshots/liquid.png), [Liquid B](../benchmarks/ui/screenshots/liquid2.png) | The diagonal and checker pattern move across the letterboxed image. Color boundaries diffuse under the panel while foreground icons stay sharp. Compare the [untinted probe](GLASS-RENDERING.md). |
| [Menu](../benchmarks/ui/screenshots/context.png), [narrow](../benchmarks/ui/screenshots/narrow.png) | Popup clipping, playback paused after drag seek and compacted stock order |
| [Compact](../benchmarks/ui/screenshots/compact.png), [Classic](../benchmarks/ui/screenshots/classic.png), [Minimal](../benchmarks/ui/screenshots/minimal.png) | Portrait with light translucency, attached opaque bar over a ramp, OLED with motion off |
| [Large](../benchmarks/ui/screenshots/large.png), [fullscreen](../benchmarks/ui/screenshots/fullscreen.png) | Windows accent, custom caption, full button row and independent fullscreen placement |

The screenshots show synthetic test material in the actual SDR client. Inspection caught incorrect effect ordering and idle text showing through the menu. Both were corrected. The final release captures include the smoother shadow. The capture harness skipped obscured windows and succeeded on retry. Still frames cannot qualify animation smoothness or flicker.

## Cost against the Phase 3 working tree

[Pre-edit events](../benchmarks/ui/preui.txt) · [Detailed results](../benchmarks/ui/summary.csv) · [Samples](../benchmarks/ui/samples.csv)

Two 10-second AVC runs per state, in forward and reverse order for the new UI. All used the same Balanced video profile, D3D11VA, WASAPI, 1096×616 client, Radeon 860M, 120 Hz SDR desktop and Phase 3 counter sampler. The economy row uses reduced visual settings only. The reference predates UI changes. The UI counter series predates final UI Automation, interaction polish and measurement hold corrections. CPU percent uses all 16 logical processors. CPU time is estimated from counter intervals. Pooled means omit startup and incomplete or boundary intervals. Each row includes 11–12 samples, with zero reported renderer and decoder drops. Background applications, including development work, power, cache and thermals were uncontrolled.

| State | CPU % | CPU ms/s | Resident MiB | Private MiB | Codec % | 3D % | Restart mean ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Phase 3 local | .306 | 48.94 | 169.55 | 203.71 | 7.13 | 2.38 | 649 |
| Hidden | .312 | 49.84 | 196.11 | 204.00 | 6.67 | 1.87 | 691 |
| Solid | .370 | 60.02 | 216.27 | 225.81 | 6.41 | 1.86 | 751 |
| Translucent | .384 | 61.47 | 225.67 | 228.23 | 7.14 | 2.62 | 578 |
| Frosted | .463 | 74.31 | 214.74 | 223.23 | 6.88 | 2.43 | 679 |
| Liquid | .336 | 53.66 | 206.15 | 225.42 | 6.71 | 2.48 | 780 |
| Menu open | .363 | 58.27 | 215.38 | 225.18 | 6.40 | 1.89 | 795 |
| Repeated transitions | .375 | 60.10 | 216.14 | 226.51 | 6.55 | 1.80 | 865 |
| Motion off | .403 | 64.83 | 215.83 | 223.44 | 6.58 | 1.78 | 789 |
| Economy | .429 | 67.91 | 215.11 | 223.27 | 6.40 | 1.42 | 785 |

Hidden versus reference added 0.006 CPU percentage points and 0.28 MiB private, with a 26.56 MiB larger working set. Against Solid, Frosted added 0.093 CPU points and 0.57 process 3D points. Liquid added 0.62 process 3D points. The lower Liquid CPU observation does not establish a saving. These tests used the default lens-off setting. Sampled copy was zero except repeated motion at 0.0039%. Dedicated/shared GPU MiB averaged 60.4/119.9 Solid, 68.7/110.9 Frosted and 58.0/121.9 Liquid. DWM cost is outside the process counters. The numbers cannot isolate the full blur overhead. No reliable power data.

## Startup, responsiveness and retention

- [Twenty rapid launches](../benchmarks/ui/startup.csv) with visible Frosted reached first restart in median 439 ms, nearest-rank p95 541 ms and maximum 1455 ms. The [historical Phase 3](PHASE3.md) series measured 438 and 461 ms median and p95. A separate earlier attempt timed out waiting for restart on launch three after file load. Cause unknown. These are separate sessions and exclude process creation and first physical display.
- The initial two menu opens took median 5.79 ms from key dispatch to submission. Fourteen repeated opens took median 4.41 ms. The [final HEVC 4K60 checks](../benchmarks/ui/latency.csv) alternated full, off, off and full motion over four launches with four opens each. Median dispatch to submission was 2.343 ms full and 2.421 ms off, maximum 5.340 ms. Zero mpv drops in those four plays. The animation curves use [configured durations](ANIMATIONS.md). These timings exclude queueing before dispatch, compositor evaluation and scanout. End-to-end input and UI frame cadence remain unmeasured.
- The original idle hold accidentally created the Replay surface even for Hidden. The test now suppresses that allocation. [One repeat per state](../benchmarks/ui/final.txt) recorded hidden/frosted resident 101.6/124.4 MiB after EOF, then 53.9/61.8 MiB after teardown. Handles fell from 1300/2142 to 413/420. Settled private commit remained high at 259.5/269.6 MiB. These runs had substantially different private and shared accounting from the first series. Avoid attributing the differences to the code alone. A mixed stress run retained 312 MiB resident and 341 MiB private after teardown. More work is required to separate driver and engine retention from UI cost. The live no-file home screen is a separate state from this measurement hold.

## Display timing

[Four 4K60 traces](../benchmarks/ui/timing.csv) · [Filtered presents](../benchmarks/ui/intervals.csv)

One short HEVC run per state using the [Phase 3 ETW method](PHASE3.md). All 1,216 middle events were Hardware Composed Independent Flip, with zero middle ETW drops. Of 25 total dropped presents, 24 preceded the first displayed event and one Hidden event was at 7.080 seconds near the end. mpv reported zero drops. Median display intervals were about 16.68 ms. P95 was 16.77 ms Hidden, 24.96 Solid, 16.75 Frosted and 24.99 Liquid. Further matched long runs are required to attribute these tails. The traces track video presentation only.

## Reproduction and provisional budgets

Use the [same fixtures and desktop prerequisites](PHASE4.md). Before changing a reference build, preserve two soak runs with labels preui1 and preui2 under target/phase3. Keep the reference logs for ui_summary.py. It expects this machine's 16 logical processors and two runs. The other commands can run independently. Archive previous results before regenerating summaries.

```powershell
.\scripts\ui_bench.ps1 -Runs 2
python scripts/ui_summary.py
.\scripts\timing.ps1 -Overlay
python scripts/ui_latency.py
```

Investigate hidden overhead above 0.05 CPU points or 10 MiB private, visible UI above 0.20 CPU points or 35 MiB private against a same-session reference, or menu submission above 8 ms p95 on this machine. Require no new steady playback drops and no persistent hidden animation, progress or blur work. These are proposed investigation thresholds. Repeat under controlled power with DWM and allocation traces before enforcing release targets. Use Solid, reduced transparency or Battery Saver when effects are unsuitable.

## Remaining scope

The Liquid lens is bounded edge magnification. Optical refraction and an explicitly downsampled blur path remain open. The compositor controls blur resolution. Icon treatments change emphasis around system glyphs. Distinct filled paths for every glyph, arbitrary shortcut rebinding, continuous theme interpolation, timeline thumbnails, an in-app combined screenshot action and system media controls are absent. Frame export offers video or video with subtitles. Combined UI captures are test-only. See [manual qualification](PHASE4.md) for HDR, accessibility, native window behavior, audio and performance follow-up.
