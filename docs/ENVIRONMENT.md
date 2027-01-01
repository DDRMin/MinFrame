# Local audit · 2026-12-27

## Private SDK trial · 2027-01-01

The [native build](../scripts/sdk/BUILD.md) used x64 VS 18.13.2, MSVC 14.52.37025, Windows SDK 10.0.28000.0, Python 3.15.3, CMake 4.3.1-msvc1, Ninja 1.13.2, LLVM 22.1.8, NASM 3.02 and Meson 1.13.1. The last three were unpacked locally after verification. The [evidence report](SDK-QUALIFICATION.md) records disk use, playback conditions and limitations. The application still uses Rust 1.101.0 x86_64-pc-windows-msvc.

## Distribution tools · 2026-12-30

For the [license audit](NATIVE-AUDIT.md) use Python 3.11+, the matching Rust toolchain with rust-docs, and `cargo fetch --locked` to cache all registry archives, including dependencies outside the Windows build. Only the native x64 MSVC target is built. The private SDK backup is in the ignored native tree alongside the investigation inputs.

The native x64 environment probe passed with Rust and Cargo 1.101.0, VS 18 Build Tools, Python 3.15.3 and the existing hardware. The workspace now links the static MSVC CRT. [Packaging](RELEASE.md) used the installed 7-Zip 26.06 x64 to extract pinned compiler files under target, without installing NSIS. WinGet 1.30.320 validated the development preview. The local actionlint 1.7.12 AMD64 ZIP matched SHA-256 `6e7241b51e6817ea6a047693d8e6fed13b31819c9a0dd6c5a726e1592d22f6e9`. It is optional. No machine installations or system settings changes were required.

## Native input qualification · 2026-12-29

The installed 64-bit PotPlayer history identifies 261021. Its DLL reports 1.7.23172.0. Only shipped English menu labels, history and version metadata were read for comparison. No configuration was reset. Release tests used 2880×1800 at 120 Hz, 175% scale, 10 bpc and SDR. The Rust toolchain, dependency set and drivers are unchanged. See [input verification](BENCHMARKING.md#shortcut-verification).

## UI qualification · 2026-12-28

The icon build uses `x64/rc.exe` from the Windows SDK. Set `WindowsSdkDir` to the SDK root for a nonstandard installation. The default search starts at `Windows Kits/10` under Program Files (x86). The tested SDK included `10.0.28000.0`.

Same x64 toolchain and installed engine. The active Windows 11 desktop reported 2880×1800 at 120 Hz, 10 bpc, Advanced Color off. A 1096×616 client resolved to scale 1.75. DirectComposition device 3 accepted the Gaussian effect. See [glass proof](GLASS-RENDERING.md) and [measurements](PHASE5.md). Desktop checks use the existing Python, FFmpeg, FFprobe, PresentMon and Windows accessibility interfaces. No installation or display setting changes.

## Phase 3 additions

The AMD CNext PresentMon-x64.exe reported revision `769c9cb842054ce20eed8d4200569f54c292f4b8`. Authenticode reported a valid Advanced Micro Devices signature and check-x64.ps1 confirmed PE32+ AMD64. The CLI worked without elevation using per-child PID targeting and isolated ETW session names. WPR status was idle. No driver, HDR, privilege or system tool installation changes. Power and thermal conditions were uncontrolled. Process memory EX2, GPU Process Memory and GPU Engine counters were available. See [qualification](PHASE3.md).

## Phase 2 additions

Launch checks confirmed a native AMD64 process with no WOW64 translation. During the final paired trials 81–84 loaded images per MinFrame snapshot and 92 per mpv snapshot checked as AMD64 PE32+ from module files. These are point-in-time inventories. The only staged third-party library remains the pinned libmpv. A fresh DXGI/DisplayConfig query confirmed 2880×1800 at 120 Hz, 10 bpc and Advanced Color disabled. The active GPU counters expose 3D, copy and Video Codec Engine. Administrator elevation, drivers and display settings were not needed.

No standalone mpv was found on PATH. A matching verified upstream comparator was staged only in target/phase2/standalone. Registry and file checks found MPC-HC 2.8.6 x64 under %ProgramFiles%\MPC-HC with MPCVR\MpcVideoRenderer64.ax and PotPlayerMini64.exe under %ProgramFiles%\DAUM\PotPlayer. Their active settings were not changed or measured.

The directory initially contained only target/audit (existing media, DXDiag, sources, probes and SDK archive). Preserve it. It is ignored and cargo clean would delete it. No Git metadata was present. Git 2.56.1.windows.2 works.

## Build requirements

- Windows 11 Home Single Language build 26300. Rustup under %USERPROFILE%\.cargo\bin, stable x86_64-pc-windows-msvc only. rustc 1.101.0 (4fe83d837, LLVM 23.1.8), Cargo 1.101.0, rustfmt 1.12.0 and Clippy 0.1.101 responded. The launch environment lacked recent user PATH changes. Prepending the registered user PATH for this session restored tools.
- vswhere found %ProgramFiles(x86)%\Microsoft Visual Studio\18\BuildTools, VC\Tools\MSVC\14.52.37025\bin\Hostx64\x64. CL 19.52.37032, dumpbin 14.52.37032.0. rustc rebuilt and ran the 64-bit pointer assertion with the MSVC linker. SDK under %ProgramFiles(x86)%\Windows Kits\10, bin versions 10.0.26100.0 and 10.0.28000.0. Both x64 DXC and FXC from 28000 compiled a pixel shader (SM6 and SM5 respectively).
- Playback requires the DLL in [dependencies](DEPENDENCIES.md). Existing target/audit/mpv has the DLL and include/mpv/client.h. dumpbin confirmed AMD64 PE32+ and Windows system/API-set imports. Archive SHA-256 matched upstream release metadata. DLL and header matched ZIP entries. An x64 ctypes probe with System32 dependency search returned API 2.7, initialized gpu-next with D3D11 composition at 960×540, exposed a nonzero display-swapchain and terminated. mpv warned it could not query swap chain output information. HDR remains unvalidated.

## Device and optional tools

- Existing target/audit/dxdiag.txt (20:41 local, CIM unavailable in sandbox) reports AMD Ryzen AI 7 350, Radeon 860M driver 32.0.32031.5009, 32768 MB RAM (30506 MB OS-visible), Lenovo HDR display 2880×1800 at 120 Hz, BT.2020/PQ capability, advanced color supported. Active HDR not established. DXVA lists H.264, HEVC Main/Main10, VP9 profiles 0/2 and AV1 profile 0. These are advertised capabilities. Free space via Get-PSDrive at audit was ~40 GiB on D and ~176 GiB on C.
- Python 3.15.3 under %LOCALAPPDATA%\Programs\Python\Python315. Gyan FFmpeg 9.1 full build under %LOCALAPPDATA%\Microsoft\WinGet\Packages\Gyan.FFmpeg_*\ffmpeg-9.1-full_build\bin. FFprobe read the existing 6 s AVC High 720p30 clip. These are development tools only.
- System32 WPR 10.0.26100 enumerated profiles. No WPA, xperf, RenderDoc or D3D11 debug layers / DXGI debug DLL found in standard locations. Graphics Tools and full Windows Performance Toolkit functionality unconfirmed. AMD-private PresentMon-x64.exe in %ProgramFiles%\AMD\CNext\CNext only, not tested as an independent CLI. No optional profiler is required to build. No system changes made.
