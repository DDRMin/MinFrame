# Regional video glass

## Control highlights

Buttons, menu rows and appearance options share two Direct2D gradient brushes. The first draws a soft reflection across the face. The second picks out opposite edges when Rim is enabled. Hover stays neutral, selection adds the accent colour and a press darkens the face. These highlights reuse the panel backdrop without adding a blur, video sample or composition surface per button.

The painter creates the brushes on first use and releases them with the UI device. Solid mode, Battery Saver and resource creation failures use flat feedback. Keyboard focus keeps its own outline. Opening or dismissing a menu updates its button even while playback is paused. Motion Off applies the new state immediately.

## Panel backdrop

[Initial moving test A](../benchmarks/ui/probe0.png) and [test B](../benchmarks/ui/probe1.png) show the same clip bounds across changing content. The test used an unpainted 750 × 300 pixel region during development. The working controls add a separate foreground. Screenshots are actual client-area captures using a test-only FFmpeg tool. There is no capture in the presentation path.

1. Retain the idle mpv composition swap chain as before. Bind the same COM object to a child source visual in client coordinates for each visible glass surface.
2. Restrict that source to the panel plus three Gaussian standard deviations of sampling margin. Apply the [native Gaussian filter](https://learn.microsoft.com/en-us/windows/win32/api/dcomp/nn-dcomp-idcompositiongaussianblureffect) to its parent. DWM chooses the filtering implementation. Intermediate resolution, transfer function, precision and bandwidth are not exposed.
3. Restrict the result again with a rounded rectangle. The foreground tint, outline, optional local shadow, text, focus and controls are drawn above it. Popup and transport masks are independent. Overlap samples the original video. The outer effect does not blur the underlying controls. A small configured shadow may extend outside the mask.
4. Liquid uses 1.15 times the selected sigma with a lighter tint, subtle inner edge and optional rim. Its optional edge lens scales a blurred source around the panel center beneath an inset regular sample. This bounded magnification is an approximation, with an extra filter branch. It is not a physically based refraction shader. Keep it off by default.
5. The post-video plane already includes scaling, margins, rotation and mpv-rendered subtitles. No shader or media-provided texture is loaded. DWM keeps the blur current on presents. A completed exit detaches the branch. Solid and translucent surfaces have no blur branch. Failure retries with translucency, and accessibility preferences can force solid. Press I to inspect the requested and active transport material.

The [libplacebo hook order](https://libplacebo.org/custom-shaders/) places OUTPUT after target conversion and alpha handling, before final dither. An alternative using [gpu-next shader options](https://mpv.io/manual/master/) would need verified target transfer handling, transformed masks, coalesced parameter changes, owned list entries and screenshot synchronization. The successful native test avoided installing or running such a shader. Source research alone does not establish shader support on this DLL.

The wide Appearance page uses a clipped, scaled reference to the same retained chain. A transparent opening in the foreground exposes this preview. The miniature bar filters its own local region in source coordinates when enabled. It does not run another decoder. No periodic progress wake is required while the workspace is open.

Keep the opaque RGB10A2 chain and existing PQ guards. No PQ arithmetic, reference-white override, video readback, full-window transparency or Windows HDR change was added. Live filtering is disabled for a PQ session. Separate SDR graphics rely on Windows composition. HDR luminance, SDR white, output on mixed displays, physical boundaries, gamma fidelity, rotated footage and colorimetric accuracy are unqualified. The test patterns establish only visible effect behavior on the observed SDR desktop.

The video and subtitle frame commands call mpv's screenshot-to-file with literal local PNG filenames from a Save dialog. They operate upstream of DirectComposition and need no hide timer. Capturing the application including controls remains a test harness function. See [measurements](PHASE5.md).
