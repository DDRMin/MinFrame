# Keyboard shortcuts and mouse controls

Use **F5 → Keyboard shortcuts** or **Shift+F9**. The page is also reachable through Settings in More. Search by action, stable ID or key name. Open Category to filter. A number in parentheses counts additional bindings. Open the action to see every binding.

## Change a shortcut

1. Choose **Add shortcut** or open a current binding. Press the combination once, then release the keys. The recorder accepts standard keys, F1–F24, punctuation, navigation, the numeric keypad and media keys. A modifier alone does nothing. Escape cancels.
2. To bind a mouse gesture, choose Mouse target, then click or double-click on the recording row, or turn the wheel while it has focus. Ctrl, Shift and Alt work with the mouse. Windows-key mouse combinations work only when delivered by Windows. Left clicks on the control bar stay reserved for controls and sliders.
3. Choose **Save**. If a combination is taken, review both actions and the affected context. Replace removes the old assignment. Swap exchanges the two selected bindings when editing an existing one. Choose Record another or Cancel to leave it unchanged. Duplicate assignments to the same action do nothing.
4. Use **Clear this shortcut** or highlight an existing binding and press Delete. Empty actions stay empty. Reset to default restores the action. Filter by category to reset a group. If a reset would take a key from another group, release that key first. Restore all shortcuts resets the custom bindings, increments and repeat option after confirmation. Named copies survive.

Changes apply to the current session immediately after a successful write. The **Preset** page switches between PotPlayer compatible, Custom and named copies. Editing a preset creates a Custom configuration. If another custom configuration would be displaced, it is saved under a numbered Previous custom name. Choose Save as named preset to keep a snapshot. Import uses an unused filename stem as the new preset name. Export writes the active profile to a local TOML file.

## Focus and recovery

- F9 restores automatic controls and focuses Play when available. Shift+F9 opens the editor even with no ordinary shortcuts. Escape cancels recording first. In normal use it dismisses the active panel, clears focus or leaves fullscreen. It never quits. Alt+F4 remains native. Quit in More can also have additional local bindings.
- The active popup takes priority. Arrows and Tab navigate rows. Space and Enter activate focused buttons. Escape returns to playback. Idle Tab navigates controls. With playback focused, Tab and Shift+Tab show information. A focused timeline or volume slider takes Left and Right. Typing in search, preset name, increment and time fields cannot trigger playback commands. Use Backspace to edit. Go to time accepts seconds or hh:mm:ss.
- Windowed and fullscreen playback share one map. A local action works only with a suitable window or loaded media. Files, tracks and chapter rows are contextual selections. Reopen remembers the current or most recent selection within the process. Individual menu items tied to changing media, settings choices, navigation and direct manipulation are not persistent application actions.
- Input stays local. There are no global registrations, hooks or SMTC integration. Windows system combinations remain with the shell. Right Alt with Ctrl is treated as AltGr. OEM punctuation names describe Windows virtual-key positions, which can have different legends on other layouts. Numeric Enter is separate. The application does not consume arbitrary Win+key accelerators.
- Hold to repeat is optional under **Increments and repeat**. Discrete commands ignore auto-repeat. Interactive seeks use the existing bounded engine submission path.

## Compatibility evidence

The installed x64 PotPlayer history identifies **261021** (2026-10-21), with PotPlayer64.dll file version **1.7.23172.0**. Read-only inspection of its shipped English menu catalogue and history did not launch, reset or edit PotPlayer. The catalogue includes F3 and Ctrl+O, F4, Enter and Alt+Enter, Shift+Slash for audio reset, the speed toggle and the bracket commands. The installed labels use placeholders for several intervals.

The [261021 command index](https://wikiwiki.jp/potplayer/参照/コマンド一覧) distinguishes playback from DVD and TV commands and describes Ctrl+T as cycling topmost modes. The [shortcut tutorial](https://potplayer.multimediaplayer.net/tutorials/shortcuts/) gives the seek and subtitle intervals and chapter modifiers. Indexed excerpts from [Softlay](https://www.softlay.com/articles/keyboard-shortcuts-for-potplayer) support the 50 ms audio adjustment. Direct retrieval of that article was unavailable. MinFrame uses the installed decrease/increase labels as signed delay changes.

Differences and limits include the following.

- Mouse defaults retain MinFrame's playback click, fullscreen double-click, context menu and volume wheel. A [configuration discussion](https://forums.whirlpool.net.au/thread/9n1jnq5m) describes configurable mouse behavior. The installed text did not establish all factory mouse choices. Middle and side buttons start free.
- Ctrl+T toggles topmost. Numbers 1–4 request a windowed client size based on video dimensions, subject to limits. 6 maximizes or restores. Ctrl+E opens a PNG save dialog. The subtitle-inclusive export is separate. No stretch fullscreen, broadcast commands, F7 panel, bookmark database, TV inputs, source filters or unsupported compatibility presets. F9 and Shift+F9 are MinFrame recovery keys.
- Chapter actions use embedded chapters. [mpv keyframe seeking](https://mpv.io/manual/master/#command-interface-seek) depends on demuxer indexes. A file without another indexed frame may stay near the current position. Frame stepping needs video. A–B points are local to the current media. Set A before B. Both points must exist to loop. Adjustments move by 0.1 seconds.
- Volume, speed, subtitle position and subtitle scale increments are MinFrame choices. Speed uses 25–400 percent. Z alternates between 100 percent and the last non-normal rate used in this session. Subtitle size changes mpv scale. Embedded styling and bitmap subtitles can limit the effect of changes.
- Early F for fullscreen, F11, brackets for speed, Backspace for speed reset, Ctrl+Comma for appearance, I for diagnostics and R for reconstruction are retired. Explicit legacy input choices migrate on first load, including a user-selected fullscreen key that takes precedence over a factory mapping.

## Preset format

The local store is `%LOCALAPPDATA%\MinFrame\shortcuts.toml`. Its version 1 fields are `version`, `active`, `custom` and `named`. Appearance and placement stay separate. Only known actions, key names and parameters can be imported. There is no script or command language. The store is limited to 512 KiB, 32 named presets and 16 bindings per action. Import accepts one profile up to 64 KiB. An invalid store falls back to safe preferences and remains untouched until a successful edit. Saves flush a new sibling and atomically replace the destination.

A partial import can use the following form. Missing actions gain only unclaimed defaults. Empty lists disable every binding on an action, including its mouse and media bindings.

```toml
version = 1
steps = [5, 30, 60, 300, 5, 10, 500, 50, 1, 5]
repeat = true

[bindings]
"window.toggle_fullscreen" = ["Enter", "F11", "DoubleClick"]
"audio.toggle_mute" = []
"audio.volume_increase" = ["Up", "WheelUp", "Bar+WheelUp"]
```

The ten integers are short, medium, long and extended seek seconds, volume percentage points, speed percentage points, subtitle milliseconds, audio milliseconds, subtitle position and scale percentage points. All start at one or higher. Limits in order are 99, 3600, 3600, 3600, 100, 100, 10000, 10000, 50 and 100. Ctrl+Comma and Ctrl+Period use ten subtitle steps. Modifier order and letter case normalize on import. Bar denotes an independent control-bar gesture.

## Complete factory map

The table lists all configurable commands from the [catalogue](../crates/player-core/src/ui/registry.rs). A dash means unassigned. Fixed recovery and native Alt+F4 are described above.

| Action | Factory inputs | Stable identifier | Repeats |
|---|---|---|---|
| Open file | `F3`, `Ctrl+O` | `application.open_file` | — |
| Open folder | `F2` | `application.open_folder` | — |
| Settings | `F5` | `application.open_settings` | — |
| Keyboard shortcuts | — | `application.shortcuts` | — |
| More actions | `Menu`, `Shift+F10`, `RightClick`, `Bar+RightClick` | `application.menu` | — |
| About MinFrame | `F1` | `application.about` | — |
| Reopen current or last file | `Ctrl+Y` | `application.reopen` | — |
| Quit MinFrame | — | `application.quit` | — |
| Play or pause | `Space`, `MediaPlay`, `LeftClick` | `playback.toggle_pause` | — |
| Close media | `F4`, `MediaStop` | `playback.stop` | — |
| Decrease speed | `X` | `playback.speed_decrease` | Yes |
| Increase speed | `C` | `playback.speed_increase` | Yes |
| Normal or last speed | `Z` | `playback.speed_reset` | — |
| Playback speed | — | `playback.speed_menu` | — |
| Previous frame | `D` | `playback.frame_previous` | Yes |
| Next frame | `F` | `playback.frame_next` | Yes |
| Select chapter | `H` | `playback.chapters` | — |
| Previous chapter | `Shift+PageUp` | `playback.chapter_previous` | — |
| Next chapter | `Shift+PageDown` | `playback.chapter_next` | — |
| Previous chapter or file | — | `playback.previous` | — |
| Next chapter or file | — | `playback.next` | — |
| Seek backward | `Left` | `playback.seek_backward` | Yes |
| Seek forward | `Right` | `playback.seek_forward` | Yes |
| Medium seek backward | `Ctrl+Left` | `playback.medium_backward` | Yes |
| Medium seek forward | `Ctrl+Right` | `playback.medium_forward` | Yes |
| Long seek backward | `Shift+Left` | `playback.long_backward` | Yes |
| Long seek forward | `Shift+Right` | `playback.long_forward` | Yes |
| Extended seek backward | `Ctrl+Alt+Left` | `playback.extended_backward` | Yes |
| Extended seek forward | `Ctrl+Alt+Right` | `playback.extended_forward` | Yes |
| Seek to preceding keyframe | `Ctrl+Shift+Left` | `playback.keyframe_backward` | Yes |
| Seek to following keyframe | `Ctrl+Shift+Right` | `playback.keyframe_forward` | Yes |
| A–B repeat | `B` | `playback.section` | — |
| Set point A | `LeftBracket` | `playback.set_a` | — |
| Set point B | `RightBracket` | `playback.set_b` | — |
| Reset point A | `Shift+LeftBracket` | `playback.clear_a` | — |
| Reset point B | `Shift+RightBracket` | `playback.clear_b` | — |
| Move A back 0.1 s | `Ctrl+LeftBracket` | `playback.a_earlier` | Yes |
| Move A forward 0.1 s | `Alt+LeftBracket` | `playback.a_later` | Yes |
| Move B back 0.1 s | `Ctrl+RightBracket` | `playback.b_earlier` | Yes |
| Move B forward 0.1 s | `Alt+RightBracket` | `playback.b_later` | Yes |
| Move both back 0.1 s | `Ctrl+Alt+LeftBracket` | `playback.ab_earlier` | Yes |
| Move both forward 0.1 s | `Ctrl+Alt+RightBracket` | `playback.ab_later` | Yes |
| Toggle A–B repeat | `Backslash` | `playback.toggle_ab` | — |
| Go to start | `Backspace` | `playback.beginning` | — |
| Go to midpoint | `Ctrl+Backspace` | `playback.middle` | — |
| 30 seconds before end | `Shift+Backspace` | `playback.near_end` | — |
| Go to time | `G` | `playback.go_to` | — |
| Playlist | `F6` | `playlist.toggle` | — |
| Previous file | `PageUp`, `MediaPrevious` | `playlist.previous` | — |
| Next file | `PageDown`, `MediaNext` | `playlist.next` | — |
| Increase volume | `Up`, `WheelUp`, `Bar+WheelUp` | `audio.volume_increase` | Yes |
| Decrease volume | `Down`, `WheelDown`, `Bar+WheelDown` | `audio.volume_decrease` | Yes |
| Mute or unmute | `M` | `audio.toggle_mute` | — |
| Select audio track | `A` | `audio.select_track` | — |
| Audio output | — | `audio.output` | — |
| Cycle audio tracks | `Alt+A` | `audio.cycle` | — |
| Decrease audio delay | `Shift+Comma` | `audio.earlier` | Yes |
| Increase audio delay | `Shift+Period` | `audio.later` | Yes |
| Reset audio delay | `Shift+Slash` | `audio.reset` | — |
| Select subtitles | `L` | `subtitle.select_track` | — |
| Cycle subtitles | `Alt+L` | `subtitle.cycle_track` | — |
| Show or hide subtitles | `Alt+H` | `subtitle.toggle_visibility` | — |
| Load local subtitles | `Alt+O` | `subtitle.load` | — |
| Decrease subtitle delay | `Comma` | `subtitle.earlier` | Yes |
| Increase subtitle delay | `Period` | `subtitle.later` | Yes |
| Decrease delay by 10 steps | `Ctrl+Comma` | `subtitle.large_earlier` | Yes |
| Increase delay by 10 steps | `Ctrl+Period` | `subtitle.large_later` | Yes |
| Reset subtitle delay | `Slash` | `subtitle.reset` | — |
| Move subtitles up | `Alt+Up` | `subtitle.up` | Yes |
| Move subtitles down | `Alt+Down` | `subtitle.down` | Yes |
| Reset subtitle position | `Alt+Home` | `subtitle.default_position` | — |
| Increase subtitle size | `Alt+PageUp` | `subtitle.larger` | Yes |
| Decrease subtitle size | `Alt+PageDown` | `subtitle.smaller` | Yes |
| Toggle fullscreen | `Enter`, `Alt+Enter`, `DoubleClick` | `window.toggle_fullscreen` | — |
| Always on top | `Ctrl+T` | `window.toggle_always_on_top` | — |
| Minimize window | — | `window.minimize` | — |
| Maximize or restore | `6` | `window.maximize` | — |
| Half video size | `1` | `window.half` | — |
| Original video size | `2` | `window.actual` | — |
| 1.5× video size | `3` | `window.large` | — |
| Double video size | `4` | `window.double` | — |
| Playback information | `Tab` | `video.info` | — |
| Short playback information | `Shift+Tab` | `video.summary` | — |
| Playback and system info | `Ctrl+F1` | `video.diagnostics` | — |
| Save video frame | `Ctrl+E` | `video.save_frame` | — |
| Save frame with subtitles | — | `video.save_subtitles` | — |
| Focus playback controls | — | `ui.focus` | — |
| Show controls | — | `ui.show` | — |
| Appearance | — | `ui.appearance` | — |
| Glass and shadow | — | `ui.glass` | — |
| Panel layout | — | `ui.layout` | — |
| Timeline | — | `ui.timeline` | — |
| Window and visibility | — | `ui.behavior` | — |
| Motion and accessibility | — | `ui.accessibility` | — |
| Arrange buttons | — | `ui.buttons` | — |
| Appearance presets | — | `ui.presets` | — |
