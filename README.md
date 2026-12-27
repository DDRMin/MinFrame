# MinFrame

**Maximum quality. Minimal overhead.**

Native Windows 11 x64 media player by DDRMin · 0.1.0-dev

This technical prototype plays one or more local files sequentially in a Win32 window through an in-process libmpv client. It uses D3D11, DXGI and DirectComposition. A verified x64 libmpv DLL is required for playback. There is no external player process or installer.

## Run from this workspace

Use PowerShell from the project root with stable Rust MSVC x64, MSVC Build Tools and the Windows SDK available.

```powershell
.\scripts\environment.ps1
.\scripts\build.ps1
.\scripts\stage.ps1
.\target\x86_64-pc-windows-msvc\release\minframe.exe --profile balanced .\target\audit\video.mp4
```

Pass one or more quoted local file paths. Balanced is the default. Choose `performance` or `battery-saver` for other profiles. Space toggles pause, Left/Right seek five seconds, Up/Down change volume, F or F11 toggles fullscreen, Esc leaves fullscreen or exits. Use [ and ] to change speed and Backspace to reset to 1×. R rebuilds the presentation session. The last EOF ends playback.

Press I for a snapshot or launch with `--diagnostics` for one-second samples on stderr. See [rendering and manual tests](docs/RENDERING.md) and [measured results](docs/BENCHMARKING.md). HDR-on output is experimental and unverified.

The existing `target/audit` inputs are local and ignored. **Avoid cargo clean in this checkout** until these inputs are backed up. For a fresh checkout see [dependency setup](docs/DEPENDENCIES.md). Run `scripts/smoke.ps1` on a desktop with FFmpeg for a short interactive display test.

See [current results and limitations](docs/STATUS.md), [architecture](docs/ARCHITECTURE.md), [development](docs/DEVELOPMENT.md), [environment](docs/ENVIRONMENT.md), [benchmarks](docs/BENCHMARKING.md), [requirements](docs/REQUIREMENTS.md) and [roadmap](docs/ROADMAP.md). License selection and redistribution are pending review.
