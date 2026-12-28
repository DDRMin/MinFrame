# Native UI architecture

[ADR 004](decisions/004-overlay.md) · [Appearance](APPEARANCE.md) · [Glass](GLASS-RENDERING.md) · [Accessibility](ACCESSIBILITY.md)

## Ownership

The safe Rust `player_core::ui` module owns logical rectangles, actions, a flat list of panels, renderable nodes, menu models, navigation, selection, layout, theme resolution and bounded TOML parsing. No HWND, FFI, clocks or graphics objects enter that module. Faces encode text, glyphs, sliders and rows. The Segoe glyph mapping will need a platform-specific equivalent on Linux. The core does not provide a Linux frontend.

`desktop/frontend.rs` translates queued window messages, owns timers and dispatches through `frontend/actions.rs`. Only the dispatcher touches the engine. The mpv wakeup is still a value-only post. Shell dialogs pump nested messages, so the dispatcher posts a fresh wake after return. Slider capture is released on button-up, with cancellation via WM_CAPTURECHANGED. Timeline dragging is a local preview. Only release submits an exact asynchronous absolute seek. At most one request runs with one latest pending target. Keyboard seeks share that boundary. Volume changes are synchronous, quantized to changed percentages.

The window owns an STA, scalar chrome flags and a stable accessibility box, cleared before DestroyWindow. The client and visual tree are session-scoped. Rendering uses the same HWND and mpv-owned opaque DXGI root as Phase 3. Independent Direct2D writes land in premultiplied BGRA DirectComposition surfaces from a separate D3D11 hardware device created lazily for UI. No thread accesses mpv's immediate context. [BeginDraw](https://learn.microsoft.com/en-us/windows/win32/api/dcomp/nf-dcomp-idcompositionsurface-begindraw) supplies an already open context and an atlas offset. Apply DPI and offset once, release the context, then EndDraw even on drawing failure.

Each panel has a visual group, optional effect branch, and its own ink surface. [AddVisual](https://learn.microsoft.com/en-us/windows/win32/api/dcomp/nf-dcomp-idcompositionvisual-addvisual) with a null sibling and false places the new child on top. Compare geometry and content before invalidating or rebuilding. Reuse the brush and up to 256 DirectWrite layouts. Slider and play/pause shape changes redraw the affected panel. DirectComposition owns popup scale, offset and opacity. One outgoing page may remain attached beneath the incoming menu during navigation. Only the current model participates in hit testing and UI Automation. See [motion](ANIMATIONS.md). Changes in geometry can allocate a new surface. The progress timer is 200 ms only while playing with visible controls outside the Appearance workspace. The workspace is a modal panel with a scaled video preview, immediate hover updates and keyboard navigation. The sidebar links to the existing compact option pages. No movie frame callback drives UI. Loading feedback starts after 350 ms if loading persists. File traversal, dialogs, DLL validation and session initialization remain synchronous.

## Lifetime

Manual file replacement and Stop recreate an active session so a stale END_FILE cannot advance the new playlist. Normal sequential EOF keeps the client. A no-argument launch or interactive replacement remains on an EOF/retry screen. CLI-only files retain automatic exit after the last file. The measurement hold uses an empty frame. Idle currently initializes the pinned engine even before file selection.

During rebuild, release overlay resources, detach and commit the old visual tree, release the retained chain and terminate mpv, then attach fresh resources and restore position, pause, speed, volume and mute. Track and audio-device overrides can be lost. No subsequent raw chain pointer is acquired. See ADRs 002 and 003. A UI drawing failure gets one fresh UI device attempt without blur. A second failure is reported. Test hardware removal separately.

## Further work

Thumbnail generation is deferred. A future implementation should accept the latest file generation and preview timestamp, cancel superseded jobs, and bound a small downscaled image cache by bytes. Drop work on file change, preview exit or Battery Saver. A continuously running second decoder is inappropriate.
