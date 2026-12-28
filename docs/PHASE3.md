# Phase 3 · Playback qualification · 2026-12-27

[Display investigation and manual procedure](DISPLAY-QUALIFICATION.md) · [Hardware](ENVIRONMENT.md) · [Evidence](../benchmarks/phase3/) · [Phase 2 measurements](BENCHMARKING.md)

## Reference point

Before editing, the unchanged release passed the [build gate](../scripts/build.ps1), 11 tests, FFprobe verification of ten sources and the 720p WASAPI smoke. Recomputing pooled means from [18 playing and nine idle samples](../benchmarks/2026-12-27/samples.csv) gives 0.3913% process CPU, 204.8306 MiB private, 201.4656 MiB resident, 6.9899% codec, 2.1991% 3D, zero sampled copy and 179.7544 MiB resident after EOF. [Archived events](../benchmarks/2026-12-27/events.txt) show 488/526/440 ms to first restart (median 488), four confirmed seeks from 51.334 to 67.622 ms and zero reported drops in the [ten-file matrix](../benchmarks/2026-12-27/matrix.csv). Historical observations exclude reliable cold launch, energy use and physical display timing.

## Reproduce on a Windows desktop

Use PowerShell 7 at the repository root. Build and stage the [approved engine](DEPENDENCIES.md) first. The tools overwrite named generated files in ignored target directories. Preserve results before rerunning. Only use verified binaries. Leave HDR and driver settings unchanged.

```powershell
.\scripts\build.ps1
.\scripts\stage.ps1
python scripts/verify-engine.py
python scripts/test_qualification.py
python scripts/media.py
python scripts/stress.py
python scripts/stress.py --verify-only
python scripts/stress.py --extend hevc60 --seconds 96
python scripts/patterns.py
python scripts/patterns.py --verify-only
.\scripts\soak.ps1 -Cases hevc60-long -Label sustained
.\scripts\soak.ps1 -Cycles 2
.\scripts\soak.ps1 -Cases avc -Label lifecycle
.\scripts\soak.ps1 -Cases avc -Label finalavc
.\scripts\soak.ps1 -Cases black,steps8,steps10,full10,pqsteps,colour444,colour420 -Label charts
.\scripts\timing.ps1
python scripts/qualification.py lifecycle sustained stress finalavc charts
```

Inspect `target/phase3/*.log` for errors, decode path and EOF. The soak checks process exit, EOF count, counters and settled teardown. It prints engine errors including the known query failure. Check drops and warnings separately. `qualification.py` expects uninterrupted playback, one restart per file and unchanged generated files when computing hashes. Values unavailable in a trace stay blank. Inspect [playback](../benchmarks/phase3/playback.csv) and [performance](../benchmarks/phase3/performance.csv). Individual measurements in the latter omit the first and last second and any sample interval crossing either boundary. Process CPU is normalized over 16 logical processors. Sampling occurs about every 1.1 s on a separate PowerShell process. English Windows GPU counters are summed per PID and type. Blank counters can indicate absent instances, missing access or localization. AMD reports Video Codec Engine. GPU dedicated, shared and committed counters have different accounting from process memory. Do not add them.

## Matched AVC and startup checks

Repeating `.\scripts\benchmark.ps1 -Runs 3` then `python scripts/summarize.py` on the final release produced [18 playback and eight idle samples](../benchmarks/phase3/samples.csv). [Means](../benchmarks/phase3/summary.csv) were 0.279% playback CPU, 207.30 MiB private, 121.56 MiB working set, 7.39% codec and 2.67% 3D with zero sampled GPU copy. Idle averaged 187.18 MiB private and 100.89 MiB resident, above the stretch goal. First restart took [822, 795 and 794 ms](../benchmarks/phase3/regression.txt). File opening accounted for 587, 566 and 574 ms respectively, substantially above the archived measurements.

To investigate, rebuild the [published Phase 2 revision](https://github.com/DDRMin/MinFrame/commit/22106807617be5bc0068299927215135c3ff264f) in an empty isolated folder. These commands leave the working branch unchanged. Use the verified SDK from the main checkout.

```powershell
New-Item -ItemType Directory -Path target/phase3/baseline
git archive --format=zip -o target/phase3/baseline.zip 2210680 -- .cargo Cargo.toml Cargo.lock apps crates profiles scripts
Expand-Archive target/phase3/baseline.zip -DestinationPath target/phase3/baseline
cargo build --manifest-path target/phase3/baseline/Cargo.toml --target-dir target/phase3/baseline/target --locked --target x86_64-pc-windows-msvc --release
.\target\phase3\baseline\scripts\stage.ps1 -Dll (Resolve-Path target/audit/mpv/libmpv-2.dll)
python scripts/startup.py
```

The [20 pairs](../benchmarks/phase3/startup.csv) alternate launch order and use the same AVC source, engine and desktop. The harness sends WM_CLOSE only to its own child after the first restart. Phase 2 median and nearest-rank p95 were 441.5 and 463 ms. Phase 3 measured 438 and 461 ms. All samples are retained including the initial 3051 ms Phase 2 outlier. Rapid relaunch did not reproduce the slower starts seen during full plays. Cache, power management and desktop activity were uncontrolled. Neither a performance win nor a persistent code regression is established. These intervals start at desktop initialization, excluding process creation and ending before confirmation of physical display.

## Stress and resource lifecycle

The [two-cycle test](../benchmarks/phase3/stress.csv) ran 12 files sequentially. Six-second testsrc2 sources include 1080p60 AVC, 4K60 Main 10 HEVC (125.95 Mbit/s), 4K60 10-bit AV1 (154.28 Mbit/s), 4K60 synthetic HEVC HDR10, 1920×800 AVC with alternating 60/30 fps sections and 720×1280 portrait AVC. Bitrates include container and silent AAC. FFprobe checks VFR presentation timestamp deltas directly. Every restart reported D3D11VA and WASAPI. Every EOF reported zero renderer and decoder drops.

The [96.099 s run](../benchmarks/phase3/sustained.csv) used stream-copy repetitions of the high-rate HEVC file in one timeline. FFprobe counted 5,744 video packets, matching the reported present delta. AAC and container boundaries affect duration. This exercises sustained decoding with repeated material, with limited coverage of scene changes and real audio. Across 84 interior samples, mean CPU was 0.905%, working set 203.39 MiB, private commit 458.71 MiB, codec 70.96%, 3D 16.90% and copy 0.00%. GPU dedicated/shared averages were 270.26/356.75 MiB. Handles ranged from 1501–1502 at 5–20 s and 1499–1500 at 80–95 s. Working set ranges were 202.10–204.13 and 203.14–204.80 MiB. No sustained climb was apparent. These short runs cannot establish leak freedom, battery life, zero copies or uninterrupted playback on other hardware.

For an **unrun** one-hour session use the following. Remuxing 600 seconds at this bitrate needs roughly 9.5 GB. Each ten-minute file transition also tests reopen. For continuous single-file testing choose a duration that fits disk space. Check thermals, power and available disk first.

```powershell
python scripts/stress.py --extend hevc60 --seconds 600
.\scripts\soak.ps1 -Cases hevc60-long -Cycles 6 -Label hour
python scripts/qualification.py hour
```

## Memory attribution

[Desktop entry and lifecycle](../benchmarks/phase3/finalavc-memory.csv) use [PROCESS_MEMORY_COUNTERS_EX2](https://learn.microsoft.com/en-us/windows/win32/api/psapi/ns-psapi-process_memory_counters_ex2) in bytes. Entry follows argument handling. PrivateUsage and PagefileUsage both report private commit. SharedCommitUsage is separate. [External samples](../benchmarks/phase3/finalavc.csv) include threads, handles and GPU allocations. These cannot resolve subsecond startup transitions. Measurements below are MiB, rounded.

| 1080p23.976 AVC | Resident | Private resident | Private commit | Shared commit | Handles |
| --- | ---: | ---: | ---: | ---: | ---: |
| Entry | 7.02 | 0.88 | 1.30 | 3.19 | 98 |
| Window, before engine | 11.58 | 1.24 | 1.99 | 4.82 | 152 |
| Engine with idle VO | 54.62 | 26.07 | 47.79 | 49.85 | 896 |
| Composition attached | 57.63 | 26.21 | 47.94 | 49.86 | 926 |
| EOF | 100.36 | 56.22 | 183.30 | 169.87 | 1342 |
| 5.5 s idle | 100.39 | 56.20 | 183.55 | 169.86 | 1324 |
| Visual detached | 100.42 | 56.20 | 183.54 | 169.86 | 1324 |
| Client destroyed | 53.53 | 15.08 | 137.68 | 5.83 | 403 |
| 3 s later | 53.53 | 15.08 | 137.68 | 5.83 | 403 |

Playback averaged 121.54 MiB resident and 205.36 MiB private across six samples. The earlier [lifecycle pass](../benchmarks/phase3/lifecycle-memory.csv) also settled around 100 MiB resident with the player alive. Private bytes after EOF remain close to Phase 2. Working set depends on residency, OS pressure and shared image pages. No trimming or measured optimization explains the difference. Instrumented startup took 916 ms on the last AVC sample. Even the pre-edit smoke took 825 ms for another clip.

At idle, [4K60](../benchmarks/phase3/sustained-memory.csv) held 100.78 MiB resident and 356.01 private, falling to 53.44 and 260.97 after destruction. [Mixed playback](../benchmarks/phase3/stress-memory.csv) ended at 134.64 and 387.51 idle, then 73.99 and 280.95. The early runs preceded the activation refresh, extra detached snapshot and expanded diagnostics. Repeated transitions released substantial resources but retained different high-water marks. Residual private commit and roughly 400 handles warrant longer allocation tracing.

The window-only baseline bounds initial application cost. Dropping the visual alone left the retained engine and its swap chain alive. Terminating the player released most shared commit and GPU allocations, dropping client GPU dedicated/shared counters to zero. Three unpadded 1096×616 RGB10A2 buffers account for about 7.73 MiB. HEVC versus AVC GPU deltas are consistent with codec-dependent surfaces and render storage. Process counters cannot partition libmpv, FFmpeg, libplacebo, Rust heaps, D3D pools and driver caches. Collect allocation stacks and GPU residency in a separately authorized tracing session before assigning owners. The player already creates the engine only when given media and exits after final EOF. Keep reuse for consecutive files. The test-only idle hold demonstrates possible savings for a future empty UI. Rebuilding for every transition would reintroduce startup delay. No automatic eviction or forced working-set adjustment was added.

## Presentation timing

Nine separate release launches used the signed AMD x64 PresentMon CLI, per-process ETW, v1 metrics, no input tracking, no simultaneous soak sampling and no administrator elevation. WPR reported no recording. No additional system trace was started. The tool warned about identification of short-lived processes, so the script uses each child PID and verifies captured identity. [Filtered raw events](../benchmarks/phase3/intervals.csv) omit PID and chain addresses. [Percentiles, modes and counts](../benchmarks/phase3/timing.csv) cover one chain per run.

PresentMon marked 54 of 2,218 presents dropped. All six in each launch were Composed Flip events before the first recorded displayed event, including startup activity before continuous playback. There is no one-to-one mapping from these events to missed source frames. mpv reported zero drops. Keep the startup losses visible. Initially trimming 750 ms from the first present left startup gaps as large as 810 ms in the 24 and 25 fps trials. Instead anchor the steady interval half a second inside the first and last displayed events by submission timestamp. Sort out-of-order rows by TimeInSeconds. Use nearest-rank percentiles of available positive values. All 1,766 middle events were Hardware Composed Independent Flip with no ETW drops.

| Source fps | Middle events | Present p50 ms | Display p50 / p95 / p99 ms | Present to render complete p95 ms | Present to display p95 ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| 23.976 AVC | 213 | 41.73 | 41.69 / 41.78 / 41.87 | 1.76 | 7.21 |
| 24 HEVC | 69 | 41.63 | 41.69 / 50.00 / 50.11 | 1.85 | 10.05 |
| 25 HEVC | 71 | 40.00 | 41.66 / 41.83 / 42.44 | 1.66 | 9.66 |
| 30 HDR10 | 87 | 33.31 | 33.35 / 33.48 / 33.57 | 1.75 | 8.59 |
| 50 HLG | 146 | 20.04 | 16.70 / 25.11 / 25.16 | 1.55 | 9.28 |
| 60 AVC | 295 | 16.67 | 16.67 / 16.74 / 16.80 | 1.30 | 6.32 |
| 60 HEVC | 295 | 16.63 | 16.68 / 16.80 / 16.92 | 1.33 | 5.76 |
| 60 AV1 | 295 | 16.62 | 16.68 / 16.76 / 24.97 | 1.54 | 8.82 |
| 60 HDR10 | 295 | 16.62 | 16.67 / 16.80 / 16.85 | 1.24 | 4.84 |

At 120 Hz a refresh takes about 8.33 ms. The 25 and 50 fps cadences cannot evenly divide into these refresh periods. AV1 had one middle display interval exceeding 1.5 nominal periods (25.0324 ms). This threshold is sensitive to jitter near 25 ms. The 24 fps tail also warrants longer traces. The display intervals are ETW observations, without photodiode confirmation. Present-to-render-complete excludes work before Present. These short single trials cannot certify VRR behaviour, count every missed physical refresh, or justify changing audio sync.
