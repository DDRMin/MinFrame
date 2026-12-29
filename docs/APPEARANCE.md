# Appearance and controls

New installs and Restore all defaults use Wide controls and Liquid Glass with a sky accent and custom title bar. Existing saved choices remain in place. Press F5 and select Appearance or choose Appearance in the right-click menu. Select Liquid Glass and choose Wide under Control Layout. Floating keeps the earlier centered play ring with Liquid Glass. For the matching title bar, open Window and set Title bar to Custom. Use More styles for fonts, icon style and independent menu material. Other preferences are grouped under All settings.

Wide shows the filename without its extension, a resolution badge and available source details. The right side shows the active chapter when space permits. The timeline marks chapter boundaries and follows the preview while scrubbing. Slider handles appear during interaction. Change the number inside both skip arrows under Keyboard shortcuts → Increments and repeat → Short seek. Use Controls to limit the width or adjust the inset. Narrow windows and manually reordered buttons use the flexible row. If a shortcut drops out of the row, use More.

The full Appearance page uses keyboard-accessible cards, switches, discrete sliders and a live, cropped SDR preview of the current video. The preview controls illustrate size, layout and material. Change playback with the main transport. When idle or using PQ, a local gradient replaces the video. Smaller windows and large user scaling fall back to a compact menu. In compact menus, click a row to advance it or use Left and Right with keyboard focus. Scroll longer pages with the wheel or arrow keys. Esc dismisses a popup. F9 restores automatic visibility. Use Arrange buttons to toggle or move each button. The panel only shows buttons that fit. Right-click and the Menu key open More by default. Restore defaults at the bottom of a page resets that category. Settings also has a full reset.

Changes apply immediately. The file is `%LOCALAPPDATA%\MinFrame\appearance.toml`. The playback profile remains separate. Save a named preset under the Presets directory. Select a saved name to apply, rename or confirm deletion. Export and Import use local TOML files. Import applies the appearance. Use Save to keep a named copy. Placement is a separate normal rectangle in placement.txt, clamped to an available monitor when restored. Diagnostic and test launches skip placement.

## Fullscreen controls

Choose **F5 → Window & visibility → Playback bar**. **Auto-hide** and **Always show** apply to both windowed and fullscreen playback. The Auto-hide playback bar switch in Appearance changes the same preference. Hidden and Cinema remain available in Window & visibility. F9 restores Auto-hide and focuses the controls.

In fullscreen with Auto-hide, move the pointer anywhere from the top of the bar to the bottom of the screen, including either bottom corner. Moving above that strip starts a short slide and fade immediately. Moving back reverses it. Pausing, dragging, menus and keyboard focus keep the controls visible. Playback shortcuts such as M and the arrow keys show them for the configured delay. Windowed playback uses the wake region and hide delay.

In both modes, MinFrame raises bottom-aligned dialogue as needed to clear the bar until it finishes hiding. Alt+Up, Alt+Down and Alt+Home adjust the underlying position, which returns when the bar disappears. Hardcoded subtitles are part of the picture. Explicitly positioned ASS artwork may also stay in place.

## Version 1

```toml
version = 1
custom = 9222911
buttons = ["mute", "volume", "previous", "back", "play", "forward", "next", "audio", "subtitles", "speed", "playlist", "settings", "fullscreen", "more"]
hidden = ["playlist"]

[choices]
theme = 0
layout = 0
material = 0
motion = 0
visibility = 0
```

Keys use kebab case. The [schema table in source](../crates/player-core/src/ui/appearance.rs) gives page, display name, default zero-based index and all accepted choices. Keep indices stable within this version. Layout indices 0 through 3 retain their earlier meanings. Wide is 4 and Full is max-width index 6. Missing entries use layout and material defaults. Wide uses Full width with side margins, 30-unit corners, an 18-unit bottom inset, a 6-unit rail, text-colored progress and a separate [shortcut profile](SHORTCUTS.md) with five-second skips by default. Liquid selects sky blue, 48% tint, blur setting 12, 24-unit corners outside Wide and a two-second delay unless explicitly overridden. Numeric slider stops are sorted independently of serialized order. The menu values remain zero-based indices. An existing partial preset without a material retains the original Frosted choice. Version 0 and partial button lists migrate by appending missing known IDs in canonical order. Custom RGB is a 24-bit integer. Reject duplicate or unknown actions, invalid indices, unsupported versions, unknown fields and files over 32 KiB. Treat imports as inert data. No commands, shaders, paths or font files can be supplied. Invalid local data falls back to defaults and is left alone until an explicit change. Writes use a new sibling file, flush and atomic replacement. Concurrent editors are last-writer-wins.

## Precedence

System high contrast, reduced transparency, explicit contrast, disabled transparency and 100% opacity force solid. Battery Saver, disabled blur, unqualified PQ and effect failure fall back to translucency for glass requests. Idle menus are solid for legibility. Windows animation restrictions and Off take priority. Reduced and Battery Saver shorten transitions. Performance and Balanced honor the selected appearance. Overrides do not rewrite preferences. No automatic profile switch.

Custom accents may resolve to a safer fallback at extreme brightness. Fonts are limited to the supplied menu. Legacy input choices migrate separately. Button styles adjust the surrounding silhouette, with the same system glyph family. F9 and Shift+F9 remain fixed for recovery.
