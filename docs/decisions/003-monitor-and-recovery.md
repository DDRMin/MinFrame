# ADR 003 · Bind colour policy to the host monitor

Accepted for the pinned Windows prototype. Extends [ADR 002](002-composition.md). Supersedes its manual-only recovery behavior.

## Evidence and decision

The pinned [D3D11 helper](https://github.com/mpv-player/mpv/blob/5338090dfa2481ae6097ec998b514516c5bd3f7c/video/out/gpu/d3d11_helpers.c) unconditionally queries the chain before applying requested overrides. It obtains OutputWindow from the chain descriptor. That window is absent in composition mode. The [context](https://github.com/mpv-player/mpv/blob/5338090dfa2481ae6097ec998b514516c5bd3f7c/video/out/d3d11/context.c) also returns no display target or reference white to gpu-next in composition mode. Auto-detection alone cannot establish colour correctness.

Query the real host HWND through MonitorFromWindow, fresh DXGI enumeration and DisplayConfig. Feed an explicit target into mpv at idle creation. Embed the [Windows compatibility manifest](https://learn.microsoft.com/en-us/windows/win32/sysinfo/targeting-your-application-at-windows-8-1) so IsWindows10OrGreater allows the helper to configure the colour space. The probe still logs an error, followed on this machine by successful G22/P709 configuration. Keep both records visible. Fail back to an SDR session for an unsupported HDR request. See [rendering](../RENDERING.md).

On a detected invalid device, replaced chain or changed target policy, release the visual tree and client in order. Acquire the replacement only on a new idle session. Restore transport state where possible and bound automatic retries. A restart may briefly interrupt audio and video. It avoids racing a newly sampled borrowed pointer.

## Alternatives

- Letting the host override SetColorSpace1 on a live chain races libplacebo and may tag already converted pixels incorrectly.
- HWND embedding supplies a real window to mpv and is worth revisiting if monitor tests fail. It changes input routing, child-window lifetime and overlay constraints.
- The application-managed D3D11 render API permits custom signalling and pacing but would transfer resource, synchronization and presentation work to MinFrame. There is no measured reason to accept that cost yet.
- FP16 scRGB is a possible fallback for HDR desktops. It doubles storage per pixel relative to RGB10A2 and requires validation of SDR white scaling and compositor behavior. Keep it as a test candidate.
