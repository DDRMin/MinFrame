# Native UI architecture

[ADR 004](decisions/004-overlay.md) · [Appearance](APPEARANCE.md) · [Glass](GLASS-RENDERING.md) · [Accessibility](ACCESSIBILITY.md)

## Ownership

The safe Rust `player_core::ui` module owns logical rectangles, actions, a flat list of panels, renderable nodes, menu models, navigation, selection, layout, theme resolution and bounded TOML parsing. No HWND, FFI, clocks or graphics objects enter that module. Faces encode text, glyphs, sliders and rows. The Segoe glyph mapping will need a platform-specific equivalent on Linux. The core does not provide a Linux frontend.

`desktop/frontend.rs` translates queued window messages, owns timers and dispatches through `frontend/actions.rs`. Only the dispatcher touches the engine. The mpv wakeup is still a value-only post. Shell dialogs pump nested messages, so the dispatcher posts a fresh wake after return. Slider capture is released on button-up, with cancellation via WM_CAPTURECHANGED. Timeline dragging is a local preview. Only release submits an exact asynchronous absolute seek. At most one request runs with one latest pending target. Keyboard seeks share that boundary. Volume changes are synchronous, quantized to changed percentages.

The clock, playhead and chapter heading prefer a live drag, then the latest requested absolute time, then the engine position. The taskbar follows committed seeks only. The [backend](../crates/mpv-backend/src/seek.rs) waits for the latest command reply, seek start and playback restart in order. An older restart cannot clear a newer target. A failed request or file change clears the target. A five-second timer returns the display to the engine clock if confirmation never arrives, including when paused. This leaves decoding and the engine request alone.

The window owns an STA, scalar chrome flags and a stable accessibility box, cleared before DestroyWindow. The client and visual tree are session-scoped. Rendering uses the same HWND and mpv-owned opaque DXGI root as Phase 3. Independent Direct2D writes land in premultiplied BGRA DirectComposition surfaces from a separate D3D11 hardware device created lazily for UI. No thread accesses mpv's immediate context. [BeginDraw](https://learn.microsoft.com/en-us/windows/win32/api/dcomp/nf-dcomp-idcompositionsurface-begindraw) supplies an already open context and an atlas offset. Apply DPI and offset once, release the context, then EndDraw even on drawing failure.

Each panel has a visual group, optional effect branch, and its own ink surface. [AddVisual](https://learn.microsoft.com/en-us/windows/win32/api/dcomp/nf-dcomp-idcompositionvisual-addvisual) with a null sibling and false places the new child on top. Compare geometry and content before invalidating or rebuilding. Reuse the brush and up to 256 DirectWrite layouts. Slider and play/pause shape changes redraw the affected panel. DirectComposition owns popup scale, offset and opacity. One outgoing page may remain attached beneath the incoming menu during navigation. Only the current model participates in hit testing and UI Automation. See [motion](ANIMATIONS.md). Changes in geometry can allocate a new surface. The progress timer is 200 ms only while playing with visible controls outside the Appearance workspace. The workspace is a modal panel with a scaled video preview, immediate hover updates and keyboard navigation. The sidebar links to the existing compact option pages. No movie frame callback drives UI.

## Start screen

The start surface is the first Tab target. Settings and the title bar take priority in pointer and UI Automation hit tests. The native file dialog adds a folder button. Its STA callback retains the chosen folder before [closing the dialog](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-ifiledialog-close). Both choices and dropped paths go through the same local media validation.

Picks and drops commit the [loading overlay](ANIMATIONS.md) before scanning. Validation failure restores the previous stage and leaves the playlist intact. A successful selection keeps the overlay until the first playback restart. Other opens retain the 350 ms delay and the measurement hold stays blank. Traversal, dialogs, DLL validation and session initialization remain synchronous. The compositor can animate during traversal, but Cancel waits for the UI thread to return to message dispatch.

## Fullscreen subtitle clearance

The layout pass computes transport bounds before deciding whether to build controls. Fullscreen hover spans the viewport width from the bar's top to the bottom edge. The extra space retains normal video gestures. Only visible controls provide button targets.

Both windowed and fullscreen playback limit [mpv sub-pos](https://mpv.io/manual/master/#options-sub-pos) to the bar's top minus ten logical units, rounded up the screen to a whole percentage of viewport height. The core keeps a higher user position intact. The dispatcher holds the adjustment while the bar's outgoing visual remains attached, so a quick reversal avoids a second subtitle move. A change of viewport, scale or window mode discards obsolete outgoing geometry. The dispatcher sends an absolute value only when the requested position changes within a session. Failure logs a diagnostic and leaves playback running.

This uses mpv's subtitle renderer and preserves the video rectangle. [libass line positioning](https://github.com/libass/libass/blob/master/libass/ass_render.c) applies to ordinary bottom-aligned dialogue. It leaves explicitly positioned graphics under script control.

## Shortcut editing and focus

The [shortcut editor](SHORTCUTS.md) uses the existing popup panel, DirectWrite labels, accent and contrast palette, motion policy, focus traversal and UI Automation snapshot. The list scrolls through filtered action rows. The recorder, conflict choices, parameter entry and preset selector use independent pages. Each page has a distinct header action so Back and Cancel never share a focus identity. The Windows adapter translates Win32 queue state and extended-key information into logical names. WM_CHAR supplies text only during entry. Activation loss cancels pending click and capture state.

The portable navigator processes recovery, recording, text, focus, popup navigation and finally the application map. Button aliases resolve to the same menu definitions. The short interval drives both seek buttons, their numeric glyphs, preview, tooltips and keyboard dispatch. Changes create and validate a candidate, atomically save the store, then swap it on the UI thread. The renderer uses the next normal layout commit. See [ADR 005](decisions/005-shortcuts.md).

## Media picker width

Playlist, Audio and Subtitles share a content-sized panel. DirectWrite measures the heading and visible rows, including Audio output, with the same semibold face and logical font sizes used to draw them. The core adds 58 units for the icon column and 22 for right padding and the scrollbar. Width stays between 160 and 560 logical units, with the viewport margin taking precedence. Long labels use the existing ellipsis.

The open picker remembers its page dimensions, typeface and text size so progress updates do not repeat text measurement. Scrolling can expand the panel for longer entries. It keeps the widest measured page until dismissal to avoid shrinking under the pointer. Reopening starts a fresh measurement.

## Windows taskbar

The window sets both WM_SETICON sizes using the current monitor DPI and keeps the private handles alive through replacement or HWND destruction. Explorer's `TaskbarButtonCreated` message posts a private notification to the dispatcher. On each notification the UI thread reacquires ITaskbarList3, calls HrInit and resends the current state. Shell failures leave playback available.

The frontend sends [playback overlays](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-itaskbarlist3-setoverlayicon) for playing and paused states, with [progress](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-itaskbarlist3-setprogressvalue) when duration is known. It tracks whole percentages and native normal or paused progress. Loading, idle, error and end clear both. The visible transport clock supplies the position when available. Otherwise a known-duration playing file with a live shell proxy uses the same timer at roughly one tick per percentage point, bounded to 300 ms through 60 s. Those ticks skip layout, rendering and cache queries. Pausing and seeking refresh the position independently.

## Lifetime

Single-file open, drop and ordinary command-line launch use `desktop/playlist.rs` to match local video siblings by a case-insensitive series prefix and a season/episode number, a part number or a spaced dash before a title. Numbered episodes sort numerically and titles alphabetically. Discovery runs once per selection, skips hidden, system and reparse entries, and checks each matched path through `Media::open`. An inaccessible directory or more than 4,096 entries leaves the selected file alone. The selection index travels with the list. Folder opens and explicit multi-file input bypass matching. The playlist menu builds just its visible rows and scrolls to the active file when opened.

Manual file replacement and Stop recreate an active session so a stale END_FILE cannot advance the new playlist. Normal sequential EOF keeps the client. A no-argument launch or interactive replacement remains on an EOF/retry screen. CLI-only files retain automatic exit after the last file. The measurement hold uses an empty frame. Idle currently initializes the pinned engine even before file selection.

During rebuild, release overlay resources, detach and commit the old visual tree, release the retained chain and terminate mpv, then attach fresh resources and restore position, pause, speed, volume and mute. Track and audio-device overrides can be lost. No subsequent raw chain pointer is acquired. See ADRs 002 and 003. A UI drawing failure gets one fresh UI device attempt without blur. A second failure is reported. Test hardware removal separately.

## Further work

Thumbnail generation is deferred. A future implementation should accept the latest file generation and preview timestamp, cancel superseded jobs, and bound a small downscaled image cache by bytes. Drop work on file change, preview exit or Battery Saver. A continuously running second decoder is inappropriate.
