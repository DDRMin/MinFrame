# Architecture

## Binary contract

MinFrame is a native **64-bit x86-64** program. Windows 11 development, CI, packaging and releases exclusively target `x86_64-pc-windows-msvc`. No 32-bit development, products, libraries or distribution. The future Linux target is `x86_64-unknown-linux-gnu`. Only player-core is intended for shared-target checks today.

Cargo defaults to the Windows triple and baseline `x86-64` CPU. Both Windows crates check Cargo's exact TARGET. The core separately rejects unsupported architectures and globally enabled AVX, AVX2 or AVX-512F. The Windows x64 workflow builds debug and release with explicit targets and checks the machine type. Distribution is disabled pending review.

Support Intel and AMD x64 processors. Keep a baseline path in every module and bundled dependency. No native-host tuning, mandatory AVX2, AVX-512 or other optional instruction sets. Use Rust runtime CPU feature detection before each optimized dispatch, including every AVX-512 subset used. Keep specializations local and test baseline equivalence. Smoke diagnostics report AVX2 and AVX-512F. No MinFrame kernel needs either today. Verify compiler configurations and run on both vendors and older CPUs before release.

Only reviewed 64-bit native dependencies may load. Validate architecture **before loading**, including libmpv and all future bundled dependencies. This build has exactly one non-system DLL. Inspect DOS and PE signatures, COFF AMD64 (0x8664), DLL characteristics, PE32+ (0x20B) and SHA-256, then use an absolute path with System32-only dependency search. A wrong architecture cannot be repaired by changing search paths. A new dependency requires extending preflight to its entire non-system closure before any constructor runs. Future Linux libraries must be ELF64 for EM_X86_64 and have verified identities.

## Responsibilities and data flow

```text
apps/windows (CLI, lifecycle, Win32 pump, DirectComposition)
    ├── mpv-backend (checked loader, private C ABI, Player)
    │       └── player-core (Playback trait, commands, events, settings)
    └── player-core
```

The core forbids unsafe Rust. It resolves typed TOML profiles at build inclusion and parses the selected one at launch. A local regular file becomes a literal UTF-8 argument. Client commands and copied events are independent of Windows. Application errors terminate the single-file session through Result. Desktop-specific composition handoff stays outside the shared trait.

The UI thread owns the HWND, COM apartment, client and visual tree. A libmpv wakeup on a foreign thread posts a value-only message. No client calls occur inside that callback. The blocking GetMessage loop drains zero-timeout events to NONE after notification. mpv event memory expires at the next wait. No extra application worker or render timer runs. Synchronous controls may stall on a slow source, which needs stress testing.

## Presentation

```text
local media → FFmpeg via libmpv → hardware decode where available
 → gpu-next / libplacebo D3D11 → DXGI composition swap chain
 → DirectComposition root visual → desktop compositor → display
```

mpv creates the device, acquires surfaces, scales and presents. The app requests `hwdec=auto`, permits software decode, and never maps a frame. The prototype does not establish a guarantee of zero internal copies. WASAPI is selected by mpv option. No application render API context or duplicated presentation loop exists.

The client requests `force-window=immediate` with real pixel dimensions before loading media. The pinned implementation exposes a borrowed address. MinFrame takes a COM reference while idle, then binds a visual with [SetContent](https://learn.microsoft.com/en-us/windows/win32/api/dcomp/nf-dcomp-idcompositionvisual-setcontent). Later addresses are compared only. See [ADR 002](decisions/002-composition.md). Resize, DPI and display messages trigger size and device checks. Skip zero-sized surfaces. Fullscreen saves placement and removes window chrome. Detected device loss or chain replacement currently ends the session with a diagnostic. Recovery requires reopening.

Shutdown detaches and commits the visual tree, releases composition references, unregisters the wakeup, releases the retained chain, terminates the client, unloads its library, closes the file guard, destroys the HWND and uninitializes COM. The stable callback allocation outlives termination.

## Planned layers

Keep UI visuals separate from video colour handling. Add Direct2D and DirectWrite only when controls need them. Power, latency and dropped-frame feedback may later inform opt-in profile adaptation. Future Linux investigation covers Wayland and X11, Vulkan or OpenGL, VA-API, PipeWire/PulseAudio/ALSA, MPRIS and native accessibility. Investigate HDR and embedding before selecting a renderer.
