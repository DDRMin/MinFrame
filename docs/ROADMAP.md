# Roadmap

1. **Stabilize presentation.** Diagnose the composition output query. Map windows to displays, verify colour space and SDR reference white, validate DPI and monitor migration, suspend/resume and GPU loss. Add bounded recovery by rebuilding a known-idle session and restoring transport state. Revisit the borrowed-address assumption with upstream.
2. **Measure playback.** Run the [benchmark matrix](BENCHMARKING.md) and test Intel, AMD and hybrid GPUs, baseline x64 CPUs, malformed files, shutdown during loading and repeated seeks. Compare profiles, power and copies. Resolve regressions before adding effects.
3. **Improve interaction.** Add accessible file selection, independent Direct2D/DirectWrite controls, keyboard focus, reduced motion, SMTC and UI Automation. Test hidden-control cost, local glass and thumbnails on battery.
4. **Prepare distribution.** Review the complete license inventory, dependency refresh and library replacement plan with DDRMin. Gate any future x64 packaging on that decision, PE inspection, baseline CPU and real-display checks.
5. **Explore Linux.** Start with x86_64-unknown-linux-gnu core tests. Investigate Wayland embedding, HDR and X11 before selecting graphics and native UI adapters.
