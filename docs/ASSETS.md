# Asset inventory

- MinFrame draws its brand tile, controls, outlines, progress marks, focus rings and shadows with native shapes. The Liquid and Wide controls use native vector geometry for seek arrows, transport buttons, waveform, captions, playlist, fullscreen and theme thumbnails. All UI copy and layout are local.
- Text uses installed Segoe UI Variable by default. Options include Segoe UI, Arial and Calibri. Icon codepoints refer to [Microsoft Segoe Fluent Icons](https://learn.microsoft.com/en-us/windows/apps/design/iconography/segoe-fluent-icons-font). DirectWrite handles layout and fallback. Private-use icon coverage depends on the Windows installation.
- No font files, icon packs, Lua scripts, GLSL files, sample films or commercial artwork are bundled. The [references](UI-RESEARCH.md) informed design choices. No assets from them ship with the application.
- [Screenshots](../benchmarks/ui/screenshots/) and glass probes are test evidence. Video content comes from FFmpeg synthetic patterns. No desktop capture dependency is needed for playback. See the [distribution gate](DEPENDENCIES.md) before packaging.
