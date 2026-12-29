# Asset inventory

- The app icon comes from the supplied `Frosted Glass Play Button.png` (SHA-256 `b7338825caad8d576a42e796e100772313b3677f849eb83a3cad62fbfbbcd145`). The [Windows icon](../apps/windows/minframe.ico) contains 17 transparent sizes from 16 to 256 pixels, including 28, 42 and 56 for 175% scaling. The executable, window class, custom caption and home screen use the same embedded resource. Keep artwork rights in the distribution review.
- The [play](../apps/windows/playing.ico) and [pause](../apps/windows/paused.ico) taskbar overlays use separate resources with a pale gradient and navy outline. Windows selects the badge position and progress colors.
- MinFrame draws its controls, outlines, progress marks, focus rings and shadows with native shapes. The Liquid and Wide controls use native vector geometry for seek arrows, transport buttons, waveform, captions, playlist, fullscreen and theme thumbnails. All UI copy and layout are local.
- Text uses installed Segoe UI Variable by default. Options include Segoe UI, Arial and Calibri. Icon codepoints refer to [Microsoft Segoe Fluent Icons](https://learn.microsoft.com/en-us/windows/apps/design/iconography/segoe-fluent-icons-font). DirectWrite handles layout and fallback. Private-use icon coverage depends on the Windows installation.
- No font files, icon packs, Lua scripts, GLSL files or sample films are bundled. The [references](UI-RESEARCH.md) informed design choices. No assets from them ship with the application.
- [Screenshots](../benchmarks/ui/screenshots/) and glass probes are test evidence. Video content comes from FFmpeg synthetic patterns. No desktop capture dependency is needed for playback. See the [distribution gate](DEPENDENCIES.md) before packaging.

To regenerate all three ICO files with FFmpeg, run [scripts/icons.ps1](../scripts/icons.ps1) with the original 1254 × 1254 PNG at the project root. The centered 832-pixel crop keeps the glass rim. Normal builds use the ICO files directly.
