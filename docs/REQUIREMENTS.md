# Product requirements

MinFrame targets high-fidelity playback and low overhead on Windows 11 x64. Preserve quality, responsiveness, resource efficiency, stability, security and maintainability together. See [binary contract](ARCHITECTURE.md) and [engineering rules](../AGENTS.md).

## Video and audio

Keep hardware decoded surfaces GPU-resident where supported and gracefully allow software decoding. Preserve 8/10-bit source precision, full and limited range, blacks, BT.709 and BT.2020 conversion, grain, chroma detail, scaling, appropriate dithering, frame pacing and A/V sync. Avoid artificial saturation, sharpening, brightness changes and interpolation by default. Verify display-aware colour management, HDR10, HLG, HDR-to-SDR tone mapping and supported Dolby Vision processing with known reference material. No certified Dolby Vision or verified HDR claim. Test Windows HDR both on and off, with and without overlays.

## Profiles

| Selection | Active luma / chroma settings | UI budget |
| --- | --- | --- |
| performance | ewa_lanczos / spline36 | full motion, local glass, optional shaders and debanding if headroom permits |
| balanced (default) | spline36 / bicubic | optimized glass, visible animation and on-demand previews |
| battery-saver | bilinear / bilinear | minimal motion, blur, thumbnails and background work |

The cheaper filters can soften scaled detail. No profile deliberately reduces source resolution, bit depth or colour correctness. All allow hardware decoding, disable debanding by default and prioritize stable presentation. Battery Saver disables live blur and caps motion in the UI. Performance and Balanced honor the requested materials. Thumbnails remain deferred. Do not implement automatic tuning until power state, GPU headroom, latency and drops can be measured.

## Interaction

Prioritize borderless cinematic viewing on OLED, pure black surroundings, restrained accents, rounded floating controls, subtle highlights, auto-hide and independent GPU composition. Support keyboard navigation, high DPI, reduced motion, UI Automation and system media controls. Avoid continuous repainting, expensive full-screen blur and UI-induced video brightness changes. See [native UI status](PHASE4.md) for current coverage and remaining tests.
