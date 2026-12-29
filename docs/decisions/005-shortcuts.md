# ADR 005 · Local input and command ownership

Accepted for the Windows x64 player, extending [ADR 004](004-overlay.md).

The prototype dispatched shortcuts in both the frontend and the desktop playback loop. An unhandled key could still change playback. Remove the second dispatcher. The portable catalogue maps stable IDs to existing typed UI actions and bounded playback operations. Use the same activation path for key, pointer, menu and UI Automation commands. Contextual choices such as a particular track index remain scoped to the current menu.

Windows translates queued input using the current thread's keyboard state. Focused widgets, menus, the recorder and text fields own input before the player. No asynchronous key polling or global hooks. Native window management stays with Windows. Preserve F9 for recovery and Shift+F9 for the editor. Test-only diagnostic messages require an explicit diagnostic launch.

Compile validated profiles to an in-memory chord index. Keep an explicit list for every known action, including empty lists. Fill missing actions only after indexing existing assignments. This allows upgrades without silently reclaiming keys. A separate versioned TOML store next to appearance preferences lets theme imports leave shortcuts alone. Persist a candidate atomically before swapping the live index. Imports select only registered IDs and never supply engine commands.

Alternatives considered included engine input.conf, a native accelerator table and a global hook. Engine bindings bypass UI focus and the shortcut editor. Win32 accelerators alone cannot represent the mouse targets and repeat policy. A hook would capture unrelated input. The existing event loop, bounded asynchronous seeks and retained surfaces already meet those needs.

See [the reference and differences](../SHORTCUTS.md) and [qualification](../STATUS.md).
