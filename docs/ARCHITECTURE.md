# Architecture

## Binary contract

MinFrame is a native **64-bit x86-64** program. Windows 11 development, CI, packaging and releases exclusively target `x86_64-pc-windows-msvc`. No 32-bit development, products, libraries or distribution. The future Linux target is `x86_64-unknown-linux-gnu`. Only player-core is intended for shared-target checks today.

Cargo defaults to the Windows triple, baseline `x86-64` CPU and static MSVC runtime. The Windows crates check Cargo's exact TARGET. The core separately rejects unsupported architectures and globally enabled AVX, AVX2 or AVX-512F. The Windows x64 workflow builds debug and release with explicit targets and checks the machine type. [ADR 006](decisions/006-windows-packaging.md) covers the separate setup process and portable storage. The [beta review](../packaging/windows/review.md) applies to SDK r2 only.

Support Intel and AMD x64 processors. Keep a baseline path in every module and bundled dependency. No native-host tuning, mandatory AVX2, AVX-512 or other optional instruction sets. Use Rust runtime CPU feature detection before each optimized dispatch, including every AVX-512 subset used. Keep specializations local and test baseline equivalence. Smoke diagnostics report AVX2 and AVX-512F. No MinFrame kernel needs either today. Verify compiler configurations and run on both vendors and older CPUs before release.

Only reviewed 64-bit native dependencies may load. Validate architecture **before loading**, including libmpv and all future bundled dependencies. This build has exactly one non-system DLL. Inspect DOS and PE signatures, COFF AMD64 (0x8664), DLL characteristics, PE32+ (0x20B) and SHA-256, then use an absolute path with System32-only dependency search. A wrong architecture cannot be repaired by changing search paths. A new dependency requires extending preflight to its entire non-system closure before any constructor runs. Future Linux libraries must be ELF64 for EM_X86_64 and have verified identities.

## Responsibilities and data flow

```text
apps/windows (CLI, lifecycle, Win32 pump, DirectComposition)
    ├── mpv-backend (checked loader, private C ABI, Player)
    │       └── player-core (Playback trait, commands, events, settings)
    └── player-core
```

The core forbids unsafe Rust. It embeds typed TOML profiles and parses the selected one at launch. Each regular local file becomes a literal UTF-8 argument. Client commands and copied events are independent of Windows. The desktop validates the entire input list and opens one file per EOF in the same client. Application errors return through Result. Desktop-specific composition handoff stays outside the shared trait.

The UI thread owns the HWND, COM apartment, client and visual tree. A libmpv wakeup on a foreign thread posts a value-only message. No client calls occur inside that callback. The blocking GetMessage loop drains zero-timeout events to NONE, including after EOF. mpv event memory expires at the next wait. The player observes drop counters and copies the last readable values. At most one asynchronous keyboard seek is outstanding. Other controls and diagnostic readbacks are synchronous. The opt-in diagnostic timer is 1 Hz and has no role in presentation. No additional application worker is required.

## Local input

[ADR 005](decisions/005-shortcuts.md) gives player-core ownership of the command catalogue, chord index, profile validation, repeat rules and focused navigation. The frontend translates queued Windows events and routes them through one activation path. A shortcut can select a closed typed command, never arbitrary engine input. Playback speed uses integer percentages from 25 to 400. File picks still pass through local media validation. The diagnostic rebuild and snapshot are test messages accepted only with diagnostics enabled. [Keyboard and mouse reference](SHORTCUTS.md).

## Presentation

```text
local media → FFmpeg via libmpv → hardware decode where available
 → gpu-next / libplacebo D3D11 → DXGI composition swap chain
 → DirectComposition root visual → desktop compositor → display
```

mpv creates the device, acquires surfaces, scales and presents. The app requests `hwdec=auto`, permits software decode, and never maps a frame. The prototype does not establish a guarantee of zero internal copies. WASAPI is selected by mpv option. No application render API context or duplicated presentation loop exists.

The client requests `force-window=immediate` with real pixel dimensions before loading media. The pinned implementation exposes a borrowed address. MinFrame takes a COM reference while idle, then binds a visual with [SetContent](https://learn.microsoft.com/en-us/windows/win32/api/dcomp/nf-dcomp-idcompositionvisual-setcontent). Later addresses are compared only. See [ADR 002](decisions/002-composition.md). Resize, DPI and display messages trigger size and device checks. Skip zero-sized surfaces. Fullscreen saves placement and removes window chrome.

The Windows adapter queries monitor identity, DXGI output colour and DisplayConfig before initialization. A target change, detected device loss or replacement requests a bounded whole-session rebuild and seek. The HWND and COM apartment outlive each session. See [ADR 003](decisions/003-monitor-and-recovery.md) and [rendering](RENDERING.md) for HDR policy and the limits of recovery.

Shutdown detaches and commits the visual tree, releases composition references, unregisters the wakeup, releases the retained chain, terminates the client, unloads its library, closes the file guard, destroys the HWND and uninitializes COM. The stable callback allocation outlives termination.

## Native controls and instrumentation

The [display qualification](DISPLAY-QUALIFICATION.md) records the pinned PQ success guard and limitations of automatic display discovery. The app rechecks the monitor when activated or manually rebuilt. The video chain stays opaque and independently presented. Keep UI blending off its back buffers.

The opt-in `--profile-memory` records process counters at desktop entry and ownership transitions. Combined with `--diagnostics` it also samples at 1 Hz. `--idle-test` holds the final engine for 5.5 s. Combining both test switches additionally keeps the HWND and apartment alive for 3 s after session destruction to observe cleanup. The blocking settle loop dispatches OS messages without calling the retired client. Ordinary EOF has no hold or profiling timer.

[ADR 004](decisions/004-overlay.md) introduces the [native UI](UI-ARCHITECTURE.md). Safe logical layout, navigation and TOML preferences live in player-core. The Windows frontend translates input, owns shell services and exposes UI Automation. A lazy D3D11 device backs separate Direct2D/DirectWrite surfaces above the opaque root. Clipped additional references to the original chain supply [live SDR glass](GLASS-RENDERING.md). Release UI branches before retiring the composition target. The no-file window currently initializes a session too.

Power, latency and dropped-frame feedback may later inform opt-in profile adaptation. Future Linux investigation covers Wayland and X11, Vulkan or OpenGL, VA-API, PipeWire/PulseAudio/ALSA, MPRIS and native accessibility. Investigate HDR and embedding before selecting a renderer.
