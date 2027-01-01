# MinFrame 0.1.1-beta.1

## Windows x64 beta · 2027-01-01

DDRMin authorized the public prerelease with [SDK r2](../packaging/windows/sdk-review.md). The public kit retains the tested native code and headers. The application now requires the r2 digest. The 28 Python tests, actionlint, 39-crate license check, AMD64 staging, release review bindings and SDK staging passed locally. The first hosted version build passed Rust checks but packaging rejected a placeholder SDK URL. Use the pinned r2 release asset after SDK publication. Physical HDR and clean Windows VM qualification were skipped for this beta. WinGet submission is deferred. Earlier entries describe development builds.

## Release requested · 2027-01-01

Physical HDR correctness and clean Windows VM qualification are skipped at DDRMin's request. See [r2 release preflight](SDK-R2.md). The r1 DLL and its installer and portable are withdrawn from consideration because two linked FFmpeg helpers carry GPL notices despite the LGPL configuration label. Preserve r1 privately. The public release still requires the reviewed native inputs and working GitHub protections.

## Private native SDK trial · 2027-01-01

[Qualification, exact hashes, blockers and owner actions](SDK-QUALIFICATION.md) · [ADR 009](decisions/009-native-sdk.md). Historical recovery ended without establishing corresponding source. Preserve the private reference and runtime pins. A separate x64 MSVC ABI build, clean rebuild, modified-object relink and playback, and local candidate installer and portable tests succeeded. Both builds showed substantial composed-flip losses in ETW despite no reported long-clip player drops. HDR was off. Keep the SDK and app private pending source, licensing, security, CPU baseline, feature, presentation, OLED and release review.

68 regular Rust tests, separate accessibility tests on both builds, 24 Python tests, build and PE checks, four per-user distribution runs including real local version upgrades, WinGet preview validation and offline release checks passed. No new hosted run. GitHub still reported administrator bypass enabled. The publication job now requires confirmation that it is disabled.

## Release preparation · 2026-12-31

[Release report and owner checklist](RELEASE-READINESS.md) · [native producer logs](NATIVE-AUDIT.md#producer-logs-recovered-on-2026-12-31). SDK redistribution and application publication remain blocked. Development version unchanged. The latest private package passed checksum, notice, architecture and preview WinGet validation. Local build checks passed with 68 Rust tests, one ignored interactive test, and 16 Python tests. Offline workflow simulation passed. No live installation, playback or HDR qualification in this review. GitHub CI at 94f026a skipped packaging, setup and WinGet. Rehearse the reviewed version on main before any protected tag.

## Click or drop to open media

The [start screen](UI-ARCHITECTURE.md#start-screen) centers the logo, name and prompt below the caption. The background opens a single native file and folder picker. Picks and drops show a [ripple](ANIMATIONS.md) until playback starts. Motion restrictions keep the loading screen static.

The x64 build passed formatting, locked workspace check, Clippy with warnings denied, 68 Rust tests, both builds and AMD64 PE and DLL checks. The separate desktop UI Automation transport test passed. On Windows 11 at 175% SDR, captures showed the centered start screen and a visible wave around the logo. All five isolated [start cases](BENCHMARKING.md#start-screen) passed, including synthetic file and folder drops, picker cancellation, file and folder playback and retry after an empty folder. Early test runs expected only one folder label and sent an ineffective command to the warning dialog. The test now accepts both shell selection states, checks the played filename and waits for the warning to close. The existing dialog, track, frame export, Stop and preset suite passed.

The 720p AVC/AAC smoke reached EOF with D3D11VA, WASAPI and zero reported renderer or decoder drops. Existing swap-chain output and MKV index diagnostics remain. Physical drag gestures from Explorer, ripple frame pacing, other display scales and HDR were not qualified. Cancel during synchronous directory scanning waits for the UI thread.

## Scope, setup controls and media resume

Fresh installs offer Just me or All users. The Start shortcut defaults on. The new [maintenance design](decisions/008-maintenance.md) supersedes the timing and scope described below. Scope controls use the parent gradient. Setup now draws checkboxes and radio controls through WM_DRAWITEM. Focus and selection leave the regular label font and color unchanged. Only a changed indicator requests a repaint. The action buttons keep their thin focus outlines. The x64 build and 65 Rust tests passed after the change. Visual, keyboard and screen reader checks are pending on the owner’s desktop. A running installed player gets the close question before staging. Resume-capable builds exchange the file, position and paused state through a temporary mapping. Older builds require a manual restart.

The local build ran 65 Rust tests including an in-memory handoff round trip. One desktop test was ignored. The 11 Python unit tests and notice audit passed. Install, repair, playback, UAC, multi-account behavior and visual inspection of these changes are reserved for the owner's manual test. The native redistribution block still applies. Use the 0.1.1-dev installer first, then run the 0.1.2-dev test build while playing a local file. Repeat with the player paused and with the Start shortcut disabled. Test each scope on a clean install.

## Installer maintenance prompts · 2026-12-30

Setup distinguishes updates and same-version repairs. It blocks newer or unrecognized installed versions and uses themed prompts for confirmation, normal player shutdown and locked-file retry. Silent modes never prompt. See [maintenance](RELEASE.md) for exit codes.

Windows 11 x64 at 175% in dark mode had an existing installation, so the ordinary desktop test refused to start. Test-only builds used separate registration and shortcut names and disposable folders. A local 0.0.9 fixture built from 1f9d986 exercised Back, update to 0.1.0-dev, retained options and normal shutdown of the open older player. Simulated newer and malformed registrations returned 1638. A held DLL triggered retry. Declining during uninstall and repair preserved both installed and portable processes. Confirming closed only the installed player. Desktop checks included silent refusal, explicit /CLOSE, playback, preference preservation and cleanup. The build passed 60 Rust tests with one desktop test ignored, plus 11 Python tests. The production registration was left alone. No published prior release, clean VM, hung-player timeout or additional display themes were tested. The native redistribution block remains in effect.

## GUI startup and Windows setup · 2026-12-30

The previously separate seek and UI edits are now tracked in acb8a42. The player uses the Windows GUI subsystem. A detached launch opened the player window without an attached console and redirected smoke output remained readable. Build and packaging checks verify the PE subsystem. The new [icon](ASSETS.md) supplies 27 sizes to the player and setup hosts.

Setup and uninstall use DirectWrite and antialiased Direct2D software drawing on native controls, with DWM handling the outer frame. On Windows 11 at 175% SDR, an initial cancellation returned an incorrect process exit after logging 1602. The window now releases the drawing resources at WM_NCDESTROY. The repeated interactive test passed cancellation, install, repair, both playback modes, removal, retained settings and cleanup. Installed and portable AVC/AAC reached EOF with D3D11VA, WASAPI and zero reported drops. Existing swap-chain and index warnings remain. The full build passed 58 Rust tests, plus 11 Python tests. Additional scaling factors, light and contrast themes, HDR and a clean offline VM remain unqualified. The native distribution block still applies.

## Licensing and release controls · 2026-12-30

DDRMin chose GPL-3.0-or-later for original code and CC0 for the [listed original graphics](../ARTWORK.md). The [native audit](NATIVE-AUDIT.md) and [release procedure](RELEASE.md) supersede earlier license-selection and draft-only notes. No upload, release, repository setting change, dependency upgrade or WinGet submission occurred. The precise SDK was backed up outside Cargo output on the same drive. Both SDK and app guards refused publication. Static dependency and corresponding-source evidence remains incomplete.

The Windows x64 working tree passed the full build gate with 58 tests. A separate staged source export excluding unrelated edits passed with 55. Both passed all 11 Python tests and verification of 39 locked registry archives and notices. The isolated accessibility test, actionlint, disposable per-user setup and repair, cross-package license comparison and cleanup passed. The isolated SDR smoke reached EOF on D3D11VA and WASAPI with zero reported drops. A private DLL copy with an appended data marker failed before approval, played after approval, then failed on a digest change and after revocation. This does not demonstrate a native rebuild. An offline draft API fixture rejected a changed asset. Hosted approval and publication, native relinking, signing, the clean offline VM and physical HDR remain unverified.

Local evaluation packages include the separate working-tree playback and UI changes. The commits omit those changes. The source ZIP includes the working inputs including the new seek module. Only a clean reviewed tag is eligible for release.

## Windows distribution · 2026-12-30

The [offline installer and portable ZIP](RELEASE.md) are built locally for evaluation. [ADR 006](decisions/006-windows-packaging.md) records the implementation. No release, upload, public package or WinGet PR was created. The working tree contained separate playback and UI edits. Those are included in the tested local player and excluded from the distribution commits. The inventory records a dirty working tree at packaging time.

The working tree passed formatting, locked workspace check, all-target Clippy with warnings denied, 57 Rust tests, both builds and AMD64 PE checks. A clean Git export of dd387e0 passed the same build gate with 54 tests. The desktop transport test passed separately on the working tree. Seven Python tests and actionlint passed. The release guard refused the missing review record. WinGet 1.30.320 validated preview manifests against the final unsigned installer hash. The proposed package directory returned 404. Recheck the namespace before submission.

On Windows 11 x64, 175% SDR, the approved temporary per-user tests exercised setup screen capture, cancellation, concurrent startup, silent progress and fully silent deployment, non-ASCII paths with spaces, both shortcut locations, registration and Explorer commands, reinstall, repair, unknown-file refusal and a simulated interruption after retiring the original directory. A running installed player caused exit 32 by default. Explicit close ended only that player. Independent portable settings, failed engine loads, uninstall and preserved profile data passed. A separate run of the non-desktop suite passed. The registration, links and test directories were removed. Initial tests left small cleanup workers in Temp, which were removed after digest checks. Subsequent tests redirect Temp into the disposable directory.

The 720p smoke and installed and portable AVC/AAC trials reached EOF using D3D11VA and WASAPI with zero reported renderer or decoder drops. Existing swap-chain output and MKV index diagnostics remain. See [startup samples](BENCHMARKING.md). Unverified items include a real earlier-version migration, hard power loss, clean disconnected VM, signing, actual hosted workflows and WinGet installs, physical HDR, assistive technology and additional DPI and system themes. Public distribution is blocked by [review and SDK availability](DEPENDENCIES.md).

## Playback bar visibility and windowed subtitles · 2026-12-29

[Playback bar](APPEARANCE.md#fullscreen-controls) now labels the shared Auto-hide and Always show choices explicitly, preserving existing preferences. The fullscreen hover strip reaches both bottom corners. Leaving starts a reversible [slide and fade](ANIMATIONS.md). Windowed and fullscreen playback keep bottom dialogue clear through the last frame of the exit. This supersedes the immediate fullscreen removal described below.

The isolated playback bar build passed the x64 gate with 52 Rust tests and both desktop checks for fullscreen controls and the shared preference. The broader results below include local timeline and play button changes tested alongside this fix.

Windows denied replacement of the old release executable, which was retained under a backup name. The x64 build gate passed formatting, check, Clippy with warnings denied, 55 Rust tests, debug and release builds and PE and DLL checks. UI Automation passed separately. The 720p smoke reached EOF with zero reported renderer or decoder drops. The existing swap-chain output query and Matroska index diagnostics remain.

All 20 isolated desktop scenarios passed together without capture, including both bottom corners, a one-pixel crossing, rapid reversal without a subtitle reset, windowed timeout and the shared Always show setting with motion off. Earlier runs encountered an extra Play click, a timeout waiting for subtitle restoration and an unavailable Minimal test window. The fullscreen timer check now keeps its simulated pointer over video while waiting.

On the 2880 × 1800 SDR desktop at 175%, paused Wide captures showed both lines of synthetic SRT and ASS dialogue above the bar at client sizes 826 × 488, 1131 × 653, 1226 × 498 and 831 × 978. Other physical DPI settings, HDR, bitmap subtitles, explicitly positioned artwork and animation frame pacing remain unverified.

## Timeline and play/pause feedback · 2026-12-29

Releasing a drag used to reveal the previous time before mpv restarted. The [timeline](UI-ARCHITECTURE.md#ownership) now holds the latest absolute target across stale clock samples and earlier restarts. In Wide, the default play/pause circle and click target now measure 42 logical units. The first trial at that size overlapped the seek hit area. Moving the timeline and timestamps up two units preserves the full seek target, glyph size, neighbouring buttons and panel bounds.

After increasing the circle from 38 to 42, the previous executable was locked and was retained under a backup name. The x64 build gate passed with 54 tests. The isolated timeline test passed at the new outer edge. At 175% SDR, captures showed Play hover and the Pause press. The cursor left before Pause hover was captured. The broader desktop results below apply to the 38-unit version.

The locked MSVC x64 build passed formatting, workspace check, Clippy with warnings denied, 54 Rust tests, debug and release builds and PE and library verification. All 19 isolated desktop scenarios passed without capture. With motion off, the [timeline test](BENCHMARKING.md#wide-controls) paused at the enlarged edge and reported 75%, 25% and 60% on successive releases. Playback restarted at 6.048 s. A backward click during playback showed 20% immediately, restarted at 2.044 s and advanced. UI Automation passed. The 720p smoke reached EOF with zero reported renderer and decoder drops.

Separate foreground captures at 175% SDR verified both icons with hover and press feedback. The existing output-query diagnostic and Matroska index warning remain. HDR, other physical scale settings and the timeout on media that silently ignores a seek remain unverified.

## Fullscreen controls and subtitle clearance · 2026-12-29

[Fullscreen Auto](APPEARANCE.md#fullscreen-controls) now uses the actual transport bounds for hover. The bar hides immediately on pointer exit and playback resume outside the controls. Shortcuts temporarily reveal it. Pausing, menus, capture and keyboard focus keep controls available. The [subtitle adjustment](UI-ARCHITECTURE.md#fullscreen-subtitle-clearance) preserves the user's position.

The locked x64 build passed formatting, workspace check, Clippy with warnings denied, 51 Rust tests, debug and release builds and PE and library verification. All 18 isolated desktop scenarios passed without capture after synchronizing the one-pixel hover test with position changes and allowing for timer delivery. A separate motion-off check verified cursor inactivity, direct clicks and menu dismissal. The 720p smoke reached EOF with zero reported renderer and decoder drops.

At 2880 × 1800, 175% SDR, release captures of synthetic two-line SRT and ASS dialogue showed the lowest bright text pixels 104 and 149 pixels above the Wide bar respectively during hover, pause and shortcut feedback. Both returned to their original rows on exit, resume and timeout. The existing swap-chain output-query diagnostic remains. Other physical DPI settings, HDR, bitmap subtitles and explicitly positioned ASS graphics remain unverified.

## Single-click menu switching · 2026-12-29

The previous release consumed outside clicks when dismissing a popup. The same left press now reaches the exposed control or the configured video gesture. Clicking the active menu button closes it. A control revealed by a popup stays available through release even in Cinema mode.

The x64 build gate passed with 49 Rust tests. All 17 isolated desktop scenarios passed without capture at 175% on SDR. The new test reproduced the lost clicks before the fix and verified Audio → Subtitles → Playlist, pause, active-button dismissal and video-click resume afterward. A separate motion-off run checked mute, volume, seeking, press cancellation and fullscreen double-click. The 720p smoke reached EOF with zero reported renderer or decoder drops. The existing swap-chain output-query diagnostic remains. Other physical DPI settings and HDR were not tested for this change.

## Local shortcuts and mouse controls · 2026-12-29

[Keyboard shortcuts](SHORTCUTS.md) and [ADR 005](decisions/005-shortcuts.md) supersede historical input instructions below. Open Settings with F5, or the editor with Shift+F9. The 96 registered actions share the existing typed UI dispatcher. F9 restores controls. Explicit old assignments migrate. Windowed Escape no longer quits, and reconstruction is reserved for diagnostics.

The locked MSVC x64 build passed formatting, workspace check, Clippy with denied warnings, 49 Rust tests, debug and release builds, AMD64 PE32+ and library checks. The isolated native suite exercised real keyboard input, menu focus, text isolation, recording, conflict cancellation and replacement, individual removal, a live Ctrl+Shift+P remap, wheel routing, named presets, TOML export and import, restart and malformed preferences. The indexed test went from 2.52 s to 3.0 s then 2.0 s. A source with only an initial keyframe stayed near the previous position on forward seek. Capture inspection at 175% SDR found and corrected a duplicate focus ring and long binding summaries. One test lost foreground and stopped safely. All four shortcut scenarios passed on rerun.

The desktop checks included 16 UI scenarios, native file and preset dialogs, track selection, both screenshot paths, UI Automation transport, a paused rebuild and 720p smoke. During development all ten matrix clips reached EOF with zero reported renderer and decoder drops. Four VP9 control and recovery runs passed. Four HEVC 4K60 menu trials recorded zero drops and median open dispatch through commit of 1.973 ms with motion and 1.946 ms without, eight opens each. Those trials preceded the final move of focus navigation into the core. Results exclude scanout and do not establish unchanged idle cost.

The existing swap-chain output-query diagnostic and Matroska index warning remain. Real AltGr and alternate layouts, dedicated media devices, physical high contrast and HDR, screen readers, IME, extended mouse hardware, sustained latency and idle power need qualification. Global hotkeys and SMTC remain out of scope. See [compatibility differences](SHORTCUTS.md#compatibility-evidence).

## Liquid control highlights · 2026-12-29

Paused release captures on the 175% SDR desktop showed [glass highlights](GLASS-RENDERING.md#control-highlights) on Audio and Subtitles. Audio stayed tinted while the pointer hovered a different track, then cleared on dismissal. The x64 build gate passed with 39 Rust tests. All 16 isolated desktop scenarios, native dialogs, track selection, screenshot export and UI Automation passed. The 720p smoke test reported zero renderer and decoder drops.

The existing swap-chain output query diagnostic and Matroska index warning appeared during desktop testing. HDR appearance, other physical scale settings and the incremental GPU cost of the highlights remain unmeasured.

## Adaptive media menus · 2026-12-28

[Playlist, Audio and Subtitles](UI-ARCHITECTURE.md#media-picker-width) now fit the rendered text. At 175% scaling on SDR, release captures showed a roughly 650-pixel playlist with all three long filenames intact, a 323-pixel audio panel and a 280-pixel subtitle panel. Mouse selection opened the requested next episode in a synthetic series. Other physical DPI settings remain unverified.

The x64 build gate passed with 38 Rust tests including proportional glyphs, cached widths, long pages and narrow windows. Native dialogs, track selection, UI Automation and 720p smoke passed. Smoke reported zero decoder and renderer drops. The existing swap-chain output warning persists.

## Taskbar and playlist picker · 2026-12-28

All 16 isolated desktop scenarios passed without capture. One recording attempt stopped at an obscured window. The auto-hide check now sends pointer leave to the test window and checks UI reports separately from shell updates.

Windows uses the tighter [glass icon](ASSETS.md) at native DPI. The [taskbar button](UI-ARCHITECTURE.md#windows-taskbar) shows playing and paused badges and progress for known durations. Playlist uses the same anchored panel, animation and radio selection as Audio and Subtitles. It reserves extra width for filenames and opens at the playing episode.

The locked x64 gate passed with 35 Rust tests, Clippy, debug and release builds and PE checks. The engine audit, dialog tests, UI Automation and 720p smoke passed. The known mpv output-query warning remains. At 175% on SDR, local captures of a fresh taskbar button confirmed a larger icon, upper-right play and pause indicators and blue and yellow progress. A grouped button with an older running instance retained its previous artwork. The new build also updated progress while minimized, during paused seeks and after resuming. A mouse test opened Playlist above the controls on episode 172 and selected 173. Explorer restart, physical DPI transitions, HDR and power impact remain unverified.

## App icon, track pickers and series playback · 2026-12-28

MinFrame embeds the [supplied glass icon](ASSETS.md) and uses it in the caption and home screen. The first desktop launch exposed an unsupported bitmap format. Conversion to premultiplied BGRA fixed it. A failed logo conversion falls back to a glyph. Audio and Subtitles keep a single radio indicator, with Esc and outside-click dismissal. [Single-video discovery](UI-ARCHITECTURE.md#lifetime) preserves the starting file and supports previous episodes, numeric ordering and automatic advancement. Matching uses filename conventions and skips directories over 4,096 entries.

The locked x64 gate passed with 33 Rust tests, Clippy, both builds, PE checks and a separate SDK digest verification. All 15 desktop scenarios passed. SDR captures at 175% showed the icon, both pickers and a three-item playlist with episode 2 selected. The unrelated fourth clip was excluded. Playback advanced from 2 to 10. After limiting playlist layout to visible rows, the full suite passed again without capture. Dialog and preset tests, UI Automation and 720p smoke passed with zero drops in the smoke run. The known mpv output-query warning persists. HDR, other scaling factors on physical displays, Explorer icon caching and very large library performance remain unverified.

## Playback and popup motion · 2026-12-28

The Play triangle now splits into rounded Pause bars and joins back up. An interrupted transition resumes from the current shape. Popups scale and lift from their anchor, crossfade on navigation, and honor reduced and disabled motion. See [animation timings](ANIMATIONS.md).

The locked x64 gate passed with 29 Rust tests, Clippy, debug and release builds and PE checks. All 14 UI launches passed, including rapid toggles, popup reversal and menu navigation. Dialog, preset, UI Automation and 720p smoke tests passed. A local recording of the release client confirmed intermediate glyph and audio popup frames on the SDR desktop at 175% scaling.

[Four 4K60 HEVC trials](../benchmarks/ui/motion-latency.csv) reported zero renderer and decoder drops. Median menu open dispatch to commit was 1.899 ms with motion and 2.324 ms with motion off, eight opens per mode. This excludes composition and scanout. Actual 120 Hz cadence, HDR output, manual Snap hover and mixed-monitor behavior remain unverified. The known mpv output-query warning persists.

## Caption and restore · 2026-12-28

The custom title bar now uses a shared 30-unit height and 42-unit buttons. Playback keeps the centered filename without the extension, and the idle title retains the DDRMin credit. The maximize button uses native hit testing for Snap, client capture for cancellation and live window state for its Restore icon and accessible label. Restoring a settings category now applies the same choices as a fresh install for that category. The x64 build gate passed with 27 tests. Native message tests verified HTMAXBUTTON, release outside, maximize and return to the original client size at 175% Windows scaling, both idle and during playback. Manual Snap hover and mixed-monitor checks remain open.

## Wide controls · 2026-12-28

Fresh installs and full reset now use Wide with Liquid Glass. Existing presets keep their indices. Ctrl+comma opens Appearance. Select Wide for the edge-to-edge timeline, centered skip controls and optional chapter heading. The earlier Liquid design remains under Floating. See [Appearance](APPEARANCE.md) and the [release capture](../benchmarks/ui/screenshots/wide.png).

The locked MSVC x64 gate passed with 26 tests, formatting, Clippy, debug and release builds, PE and library checks. The engine audit, all 12 desktop scenarios, UI Automation transport test, dialog and preset tests, and 720p smoke passed. The [ten-file playback matrix](../benchmarks/ui/wide-matrix.csv) reached EOF for every file with zero reported decoder and renderer drops. Hardware probing failed for the two 960×720 range charts, which played in software along with FFV1. The known swap-chain output query warning remains. The desktop used SDR with HDR off. Local test captures verified an active chapter and matching timeline breaks at 45 seconds, the audio menu, and a truncated title with a 960p HEVC 10-bit 23.976 FPS stream. The local test clips are excluded from the project.

See [Wide measurements](PHASE5.md#wide-controls) and [remaining qualification](PHASE4.md#manual-qualification-still-required). The wider layout uses the existing local blur path. Physical HDR and OLED, screen reader behavior, mixed monitors and sustained performance remain open.

## Liquid design revision · 2026-12-28

The preceding build used the Liquid material, sky accent, Floating layout and a custom title bar. Existing serialized choices are retained. Use Ctrl+comma or right-click and choose Appearance. See [settings](APPEARANCE.md), [player](../benchmarks/ui/screenshots/liquid-revision.png) and [workspace](../benchmarks/ui/screenshots/appearance-revision.png). The new layout reads file and track metadata, adapts to narrow windows, and shows a clipped video preview with local filtering on SDR. The preview is illustrative. Other settings categories retain the compact menus.

The locked x64 build gate passed with 25 tests, both builds, Clippy and PE verification. Eleven desktop UI launches passed including interactive changes to transparency, opacity and layout. Verified UI Automation, native dialogs and presets, audio picker mouse invocation, 720p smoke, paused recovery and the [Liquid playback matrix](../benchmarks/ui/liquid-matrix.csv). All ten sources reached EOF with zero reported renderer and decoder drops on the SDR desktop. The known mpv output-query warning persists. Separate visual comparisons used a temporary test clip from the supplied reference image. The player does not bundle this media. Earlier resource numbers below predate this revision. Repeat performance and physical-display qualification after the visual changes.

## Initial Phase 4 and 5 build

**The native UI and live SDR glass are implemented. Final acceptance remains open.** Run `target\x86_64-pc-windows-msvc\release\minframe.exe` with the staged, verified library beside it. Open a file with Ctrl+O, choose settings with Ctrl+comma, right-click for actions and use F9 to recover controls. [Release UI screenshots](../benchmarks/ui/screenshots/) · [Phase 4 tests and file map](PHASE4.md) · [Phase 5 measurements and gaps](PHASE5.md).

- [ADR 004](decisions/004-overlay.md) adds retained Direct2D/DirectWrite surfaces and clipped DirectComposition filtering of the same live video chain. The opaque root and Phase 3 display safeguards remain. PQ output disables blur. The upstream output-query warning remains on SDR.
- [Appearance](APPEARANCE.md), [motion](ANIMATIONS.md) and [accessibility](ACCESSIBILITY.md) cover four themes, four layouts, four materials, configurable actions and presets, [verified video and subtitle frame export](../benchmarks/ui/dialogs.txt), keyboard focus and UI Automation. The Liquid lens approximates edge magnification. Separate filled glyphs, arbitrary key mapping, thumbnails, SMTC and in-app combined screenshots remain open.
- The locked x64 build gate passed with 23 Rust tests, Clippy, debug/release and PE checks. The separate UI Automation, ten UI launches with and without capture, dialog/preset checks, media verification, SDK digest check, three Python tests, ten-file playback matrix, four transport checks, paused recovery and smoke passed. All twelve earlier mixed stress plays reached EOF. See the reports for test sequence and limitations. After two blocked capture attempts, the final release produced 14 unobscured client screenshots. The Compact portrait test logged an audio underrun.
- Rapid launch median 439 ms, p95 541 ms. A separate timed-out startup attempt, intermittent audio underruns and four drops in an earlier auto-hide interaction log need follow-up. No reported drops in the final matrix, four isolated AVC repeats or four 4K60 menu trials. Initial counter trials showed higher working set and private memory with visible controls. Private commit after teardown and some display-interval tails remain concerns.

## Recommended next milestone

Qualify recovery, input and presentation under sustained playback before adding adaptive profiles. Reproduce intermittent audio/startup stalls and capture allocation and DWM evidence under controlled power. Test 120 Hz animation, HDR-on luminance, calibrated OLED, mixed monitors, Intel hardware, custom Snap behavior, physical loss, real audio and assistive technology. Follow the [manual checklist](PHASE4.md#manual-qualification-still-required). No packaging or distribution pending license and platform review.

## Archived Phase 3 · 2026-12-27

### Phase 3 local qualification

Phase 2 source and reports reached main at `2210680`. The older GitHub Actions workflow remains local because the GitHub credential lacks workflow scope. Phase 3 uses that codebase with no dependency changes. The supplied Phase 3 text ends during the section 10 frame-rate list. Coverage includes 23.976, 24, 25, 30, 50 and 60 fps.

- [Display qualification](DISPLAY-QUALIFICATION.md) covers the upstream error, successful SDR setup, PQ startup confirmation, activation and manual refresh, and seven lossless OLED patterns. All seven played on an SDR desktop. HDR-on, physical calibration, MPC-HC visual comparison, multi-monitor, actual device loss and Intel testing are pending.
- [Measurements and commands](PHASE3.md) include the retained versus destroyed session, an uninterrupted 96 s 4K60 HEVC trial, twelve mixed playback cycles and nine PresentMon traces. All stress inputs used D3D11VA. PresentMon counted six early dropped presents per launch, zero in the defined middle windows. Keep testing startup, cadence tails and retained private commit. No claim of leak freedom or power efficiency. No UI change.
- The build gate passed including 13 Rust tests, Clippy with warnings denied, both MSVC x64 builds and PE checks. Three offline Python tests and the SDK digest audit passed. The [ten-file matrix](../benchmarks/phase3/matrix.csv), four transport trials, paused keyboard seek and recreation, WM_CLOSE and the 720p smoke completed. The chart run exposed missing diagnostic depth for yuv444p10. Expanded recognition and verified a separate 10-bit playback after rebuilding. [Selected events](../benchmarks/phase3/regression.txt).

## Archived Phase 2 report

Working Windows 11 x64 technical player. Read [rendering](RENDERING.md), [measurements](BENCHMARKING.md), [reproduction steps](DEVELOPMENT.md) and [open work](ROADMAP.md). Native binaries and generated fixtures stay outside Git.

## Completed

- Retained the Rust 2024 workspace, x64 guards, verified loader and idle COM handoff. Added IsWow64Process2, the Windows compatibility manifest, monitor-aware target policy, DXGI device/chain checks and bounded whole-session recreation. See [ADR 003](decisions/003-monitor-and-recovery.md).
- Playback supports multiple local arguments sequentially, pause/resume, volume, relative seeking, speed in quarter steps, fullscreen and window resizing. Keyboard seeks are asynchronous with one outstanding request. Drain through MPV_EVENT_NONE after EOF to avoid losing the next file's notification. Only dispatch MinFrame timers for its own HWND.
- Press I for one diagnostic snapshot. --diagnostics adds runtime capability/stream reports, one-second playback and DXGI count samples. Normal playback has no diagnostic timer. Ctrl-free keyboard shortcuts are listed in [README](../README.md).
- Added FFmpeg fixture generation, FFprobe assertions, desktop playback, simulated keyboard and recovery scripts, per-process measurements, comparison helpers and [saved evidence](../benchmarks/2026-12-27/summary.csv).

## Verified locally

The unchanged baseline first passed 8 tests, both builds and the release smoke. The updated release passed rustfmt, cargo check, Clippy with warnings denied, 11 tests and both MSVC x64 builds. The player reported AMD64 without WOW64. Process snapshots checked x64 module headers. No hosted CI run was performed. This checkout began Phase 2 one commit ahead of origin/main with the workflow local.

- Ten generated clips played sequentially. H.264 High, HEVC Main and Main 10, VP9 and AV1 used native D3D11VA. FFV1 and the two lossless H.264 ramps used software fallback. WASAPI opened for all ten. Zero reported VO and decoder drops in that matrix. [Per-stream results](../benchmarks/2026-12-27/matrix.csv).
- HDR was off. PQ and HLG input resulted in a reported BT.709 gamma 2.2 target. The 10-bit flip chain logged successful RGB_FULL_G22_NONE_P709 configuration. No physical colour or HDR-on validation.
- Four independent transport tests including one forced rebuild, the original 720p smoke, a Win32 key/close test and eight consecutive VP9 plays completed. The key test rebuilt a paused session near five seconds and resumed it. A deliberate rebuild exercises the normal teardown path, not a driver reset.
- Short matched AVC trials ran on AC against standalone mpv at the same mpv revision. Retained post-EOF working set exceeded the 100 MiB stretch goal. See [benchmark caveats](BENCHMARKING.md).

## Known issues and release blockers

1. mpv still logs an output-information error because the composition chain lacks an HWND. The host independently maps its HWND to DXGI and supplies settings. Verify HDR-on, target luminance, display moves, DPI, suspend and actual GPU removal. No calibrated black-level, Dolby Vision or HDR claim.
2. The lossless patterns trigger noisy D3D11/DXVA2 and missing CUDA diagnostics before software fallback. Some Matroska seeks log an index warning. The tested seeks reached the requested positions. Investigate these before treating all warning output as actionable failures.
3. Recovery is bounded and depends on detectable events. A silent GPU stall may require R or reopening. Modal sizing can defer dispatch. Ordinary close and EOF work, long-term stability, leak freedom and sustained 4K60 are unproven. A/V values are engine samples on silent tracks.
4. Intel and older baseline CPUs, true cold launch, watts, scan-out intervals and third-party renderer comparisons remain open. Hardware and settings were left unchanged. No installed profiler or missing Linux implementation blocks local Windows compilation.
5. Preserve target/audit. Distribution is blocked on [licensing and replacement review](DEPENDENCIES.md). No final UI, installer, services or automation were added. Next prioritize [manual display validation](RENDERING.md#manual-display-checks), timing traces and retained memory analysis.
