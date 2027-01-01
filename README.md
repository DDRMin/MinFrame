# MinFrame

**Maximum quality. Minimal overhead.**

Native Windows 11 x64 media player by DDRMin · 0.1.1-beta.1

This beta plays one or more local files sequentially in a Win32 window through an in-process libmpv client. It uses D3D11, DXGI and DirectComposition. A verified x64 libmpv DLL is required for playback.

## License and distribution

MinFrame is free software. You may use, modify and redistribute the original application code, including commercially, under [GPL-3.0-or-later](LICENSE), without warranty. [Listed original artwork](ARTWORK.md) is dedicated under CC0-1.0 to the extent DDRMin controls the rights. Third-party works keep their [own terms](THIRD_PARTY_NOTICES.md).

Download the Windows 11 x64 installer or portable ZIP from [MinFrame 0.1.1-beta.1](https://github.com/DDRMin/MinFrame/releases/tag/v0.1.1-beta.1). Each includes the playback engine, licenses and notices. See [using a locally modified engine](docs/LIBRARY-REPLACEMENT.md) for compatible DLLs.

Physical HDR and clean Windows VM qualification were skipped for this beta.

For the offline installer for one or all users, portable ZIP, checksums, WinGet manifests and release workflows see the [Windows release guide](docs/RELEASE.md).

## Run from this workspace

Follow the [SDK r2 instructions](docs/DEPENDENCIES.md) before staging. Use PowerShell from the project root with stable Rust MSVC x64, MSVC Build Tools and the Windows SDK available.

```powershell
.\scripts\environment.ps1
.\scripts\build.ps1
.\scripts\stage.ps1
.\target\x86_64-pc-windows-msvc\release\minframe.exe
```

Click the start screen or drop a local file or folder onto it. In the Windows picker, open a file normally, highlight a folder and choose **Open selected folder**, or browse into it and choose **Open current folder**. **Ctrl+O** reopens this picker and **F2** opens the folder-only picker. You can also pass quoted local paths at launch.

**F5** opens Settings. Choose [Keyboard shortcuts](docs/SHORTCUTS.md) or press **Shift+F9**. Fresh installs use Liquid Glass, Wide controls and the custom title bar. With an existing profile, select **Liquid Glass** and **Wide** for the chapter timeline and centered skip controls. **Floating** keeps the earlier ring around Play. Right-click or press the Menu key for tracks, chapters, output selection, frame export and more. **F9** recovers hidden controls. Changes to [appearance](docs/APPEARANCE.md) persist separately from playback profiles.

Open a single video to build a playlist from related videos in its folder. MinFrame recognizes names such as `Show S01E02`, `Show 1x02`, `Lesson - 02` and `Film - Intro`. Playback starts on the file you chose and continues in episode order. Open **Playlist** to jump to an earlier or later file. Explicit multi-file selections keep their order. Discovery skips folders with more than 4,096 entries.

Playlist, Audio and Subtitles open above the controls. The filled radio button marks the current file or track. Choose a row, press Esc or click outside to dismiss the popup.

The Windows taskbar button shows a play or pause badge and progress through the current file, including while minimized. The bar clears between files and when playback stops. Files without a known duration show just the badge.

![Liquid player running a generated test pattern](benchmarks/ui/screenshots/liquid-revision.png)

[More screenshots](benchmarks/ui/screenshots/) · [Native UI](docs/PHASE4.md) · [Live glass and measurements](docs/PHASE5.md)

Balanced is the default. Choose `performance` or `battery-saver` for other profiles. Space toggles pause, Left/Right seek five seconds, Up/Down change volume, Enter or Alt+Enter toggles fullscreen. Use X and C to change speed, Z to alternate with normal speed, and Backspace to start over. F4 closes media. Alt+F4 closes the player. Interactive sessions offer Replay after the last file. A command-line playlist exits at the end unless replaced interactively. Esc first dismisses a menu or clears focus.

Explorer opens only the player window. Press I for a diagnostic snapshot. To record samples every second, redirect stderr to a file using `./target/x86_64-pc-windows-msvc/release/minframe.exe --diagnostics -- "movie.mkv" 2> player.log`. See [rendering and manual tests](docs/RENDERING.md) and [measured results](docs/BENCHMARKING.md). HDR-on output is experimental and unverified.

[Phase 3](docs/PHASE3.md) includes the 4K60 soak, PresentMon timings, opt-in resource profiling and [OLED test charts](docs/DISPLAY-QUALIFICATION.md). No change to Windows HDR settings is required for SDR tests.

The existing `target/audit` inputs are local and ignored. **Avoid cargo clean in this checkout** until these inputs are backed up. For a fresh checkout see [dependency setup](docs/DEPENDENCIES.md). Run `scripts/smoke.ps1` on a desktop with FFmpeg for a short interactive display test.

See [current results and limitations](docs/STATUS.md), [architecture](docs/ARCHITECTURE.md), [development](docs/DEVELOPMENT.md), [environment](docs/ENVIRONMENT.md), [benchmarks](docs/BENCHMARKING.md), [requirements](docs/REQUIREMENTS.md) and [roadmap](docs/ROADMAP.md).
