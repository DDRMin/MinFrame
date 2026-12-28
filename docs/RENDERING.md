# Rendering and validation

[Overlay composition](UI-ARCHITECTURE.md) and [regional blur](GLASS-RENDERING.md) extend the retained tree. Keep the mpv root opaque, with the same source transforms and target checks. PQ sessions disable live filtering. Frame export through mpv omits the UI. Treat SDR captures as interaction evidence only.

See [Phase 3 display qualification](DISPLAY-QUALIFICATION.md) for the pinned helper investigation, PQ initialization guard, actual Windows white-level check, OLED charts and comparison procedure. The [timing investigation](PHASE3.md#presentation-timing) separates mpv counters from ETW display events.

## What runs

Windows 11 native AMD64 → libmpv client API 2.7 → FFmpeg → D3D11VA for supported streams → gpu-next with libplacebo → DXGI flip-model composition chain → DirectComposition visual on the MinFrame HWND → desktop compositor. Audio is WASAPI. The renderer and decoder run inside the application.

The pinned DLL reports mpv v0.42.0-dev-g5338090df and FFmpeg git-2026-12-27-a37b4b5. Its build inventory lists libplacebo 7.420.0. Runtime option-info returned these choices.

| Interface | Advertised by this DLL |
| --- | --- |
| VO | gpu-next, gpu, sdl, libmpv, null, image, tct, sixel, kitty, lavc |
| GPU API | auto, d3d11, vulkan, opengl |
| GPU context | auto, d3d11, winvk, win, dxinterop |
| D3D11 output colour | auto, srgb, linear, pq, bt.2020 |
| Tone mapping | auto, clip, mobius, reinhard, hable, gamma, linear, spline, bt.2390, bt.2446a, st2094-40, st2094-10 |

Only the D3D11 composition route was exercised for MinFrame. The installed render.h, render_gl.h and render_d3d11.h describe software, OpenGL and caller-provided D3D11 textures. The [mpv renderer](https://github.com/mpv-player/mpv/blob/5338090dfa2481ae6097ec998b514516c5bd3f7c/video/out/gpu_next/context.c) wraps its existing device and chain for libplacebo. MinFrame does not create a second video device, own back buffers or submit frames. There is no application readback. No claim of zero internal copies follows from this design.

## Decode evidence

The DLL feature log lists D3D, D3D9, CUDA, VA-API/Win32 and Vulkan support. An independent AVC trace with a null VO considered d3d11va, nvdec, vaapi and d3d11va-copy, selecting the last. These candidates are not a complete list of usable devices. Normal playback requests hwdec=auto. The [manual](https://mpv.io/manual/master/) documents runtime hwdec-current and hwdec-interop. Only the active method classifies decoding. Interop alone does not prove it.

[Measured streams](../benchmarks/2026-12-27/matrix.csv) used native d3d11va with d3d11 NV12 surfaces for AVC High, HEVC Main, VP9 Profile 0 and AV1 Main, and P010 for HEVC Main 10 including PQ and HLG. The two lossless AVC High 4:4:4 Predictive profile pattern encodes (4:2:0 sampling) and FFV1 reported no hardware decoder. Software fallback still used gpu-next. A method ending in -copy is copy-back. Unrecognized names remain unknown. The diagnostic surface depth derives from recognized pixel formats, not a claim about bitstream precision. FFprobe checks encoded formats separately.

## Colour and display policy

- Match the HWND's monitor to IDXGIOutput6 via a fresh DXGI factory. Match its GDI name to active DisplayConfig paths for the refresh rational, Advanced Color flag and SDR white. Skip ambiguous cloned paths. White uses the Windows [SDR white scale](https://learn.microsoft.com/en-us/windows/win32/api/wingdi/ns-wingdi-displayconfig_sdr_white_level) of 80 nits at 1000. The reported luminance is metadata, not a photometer reading.
- The observed output was 2880×1800, 120 Hz, 10 bpc, desktop space 0, Advanced Color off. Windows reported 80 nits SDR white, 0.0001 minimum and 1107 peak. Panel capability and a 10-bit surface alone do not establish HDR.
- Request RGB10A2. GetDesc1 reported format 24 (R10G10B10A2_UNORM), three buffers and effect 3 (flip sequential). Query CheckColorSpaceSupport and the actual D3D11 device. Initial verbose logs capture mpv's SetColorSpace1 result. Support flags alone cannot read back the colour space. The app never overwrites renderer signalling.
- For SDR, request full RGB G22/P709, target primaries BT.709, automatic transfer and no HDR hint. Leave mpv's tone mapping and dither depth automatic. Both PQ and HLG synthetic inputs reported BT.709 gamma 2.2 targets. SDR clips reported BT.1886. Source range tags remained distinguishable. No artificial brightness, saturation, sharpening or interpolation filters were added. The observed SDR renderer target of 203 nits for PQ/HLG is a logical render parameter, distinct from physical brightness and Windows SDR white.
- For a [Windows HDR desktop](https://learn.microsoft.com/en-us/windows/win32/direct3darticles/high-dynamic-range) reporting PQ/BT.2020 and a plausible peak, request full RGB PQ/BT.2020, a target-based colour hint, display peak and Windows reference white when available. An explicit disabled Advanced Color flag vetoes HDR. The renderer owns gamut conversion, metadata and tone mapping. Recheck the chain and target primaries/transfer on restart. Reject unsupported HDR initialization or a mismatched render target and attempt SDR. Unknown output defaults to SDR. No system HDR switch is changed.
- **HDR-on remains unverified.** The test HDR10 stream contained 1000-nit mastering peak, MaxCLL 1000 and MaxFALL 400. mpv reported all three as source properties. The signal is synthetic. Downstream HDR metadata, panel luminance, black-level accuracy, ICC behavior, gamut mapping, dithering, actual internal precision and absence of double mapping need physical validation. No Dolby Vision processing or certified output was tested.

## Lifetime and recovery

See [ADR 002](decisions/002-composition.md) and [ADR 003](decisions/003-monitor-and-recovery.md). AddRef the initial borrowed pointer only after synchronous force-window=immediate creation with no media or other client. Later compare addresses without dereferencing replacements. Keep API calls on the UI thread except the value-only wakeup post. Drain events through NONE even after EOF. A new file can otherwise miss its first wakeup. Filter messages by HWND. A modal Win32 resize can defer dispatch until exit. Repost a wake when the modal loop finishes.

Window movement, settings/display change, resize and DPI messages trigger monitor or geometry checks. On detected invalidation, rebuild the full session and restore position, pause, volume and speed. A missing position falls back to zero. One automatic recovery is allowed per file until a policy change or manual R retry. The recovery test recreates a healthy device. It does not simulate driver removal. A silent driver failure without a delivered event may still require R or reopening. No alternative renderer is silently selected.

## Manual display checks

1. Run the [matrix procedure](BENCHMARKING.md) in Windows SDR and save the logs. Press I on the full and limited ramps. Verify the dark steps are distinguishable, black levels match and no neutral ramp shows colour tints. Use reference-grade content and instruments before asserting output accuracy.
2. With HDR enabled by the user, play known PQ and HLG references plus SDR white patches. Confirm desktop PQ, the requested space, chain format, engine configuration message and BT.2020/PQ render target. Check the SDR white slider against a meter. Watch for clipping, raised blacks, abrupt brightness jumps or repeated fallback.
3. Move between SDR and HDR monitors with different scales, toggle HDR while playing and paused, maximize, resize, enter and leave fullscreen, sleep and resume. Verify routing, position, audio, aspect ratio, DPI, target changes and survival of a manual R rebuild. Test physical device loss only in a controlled lab.
4. Check lip sync with a timed flash/click source, use a frame-pacing trace, test Intel and hybrid graphics, and repeat a long session with rapid seeks and shutdown during loading. The synthetic suite uses silence and cannot verify audible sync.
