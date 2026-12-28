# Roadmap

1. **Qualify presentation.** Verify the new monitor-aware targets, reference white and session recovery on calibrated SDR/HDR displays. Validate mixed DPI, monitor migration, suspend/resume and real device loss. Revisit the borrowed-address assumption with upstream.
2. **Measure playback.** Run the [benchmark matrix](BENCHMARKING.md) and test Intel, AMD and hybrid GPUs, baseline x64 CPUs, malformed files, shutdown during loading and repeated seeks. Compare profiles, power and copies. Resolve regressions before adding effects.
3. **Improve interaction.** Qualify [native controls](PHASE4.md) with screen readers, Windows Snap, custom chrome, mixed DPI and a physical OLED. Measure DWM, input latency and retained memory with [live glass](PHASE5.md). Investigate asynchronous startup, SMTC and cancellable thumbnail previews.
4. **Prepare distribution.** Review the complete license inventory, dependency refresh and library replacement plan with DDRMin. Gate any future x64 packaging on that decision, PE inspection, baseline CPU and real-display checks.
5. **Explore Linux.** Start with x86_64-unknown-linux-gnu core tests. Investigate Wayland embedding, HDR and X11 before selecting graphics and native UI adapters.
