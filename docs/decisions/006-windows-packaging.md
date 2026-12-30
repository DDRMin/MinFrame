# ADR 006 · Per-user distribution on Windows x64

Accepted for local qualification. Public distribution still needs [review](../DEPENDENCIES.md).

Build one player with the static MSVC runtime. The prior optimized binary imported VCRUNTIME140.dll. A separate runtime installer would add a machine dependency. Inspect final imports and keep the pinned, independently checked libmpv DLL alongside the executable per [ADR 001](001-native-loading.md).

Use a separate Rust Win32 host and a plugin-free AMD64 Unicode NSIS engine. The standard NSIS distribution did not provide the required x64 stub. The [pinned compiler fork](https://github.com/negrutiu/nsis/releases/tag/v3.13.7507.353) provides one. Extract only a reviewed file list from the verified archive. Use zlib and embed the resulting engine in the launcher. Verify its bytes again under a read lock before spawning it in a fresh temporary directory. NSIS extracts the files and manages shortcuts and HKCU. Rust owns the native UI, process identity checks, exact payload verification and the directory transaction. There is no player dependency on the setup crate.

A named session mutex excludes concurrent setup windows. A worker reports completed steps by value to a blocking UI loop. During extraction, cancellation takes effect at the next safe boundary. Commit starts after the file checks. A sibling rename retains the prior files until registration succeeds. Failure attempts to restore the files and old integration options. Recovery after a power loss can require inspection. This is not a transactional filesystem or registry. The uninstaller has its own small embedded engine. It keeps preferences and lets a bounded cleanup process remove the locked host after exit.

Setup compares numeric version components and orders the project's dev, alpha, beta and rc builds before stable releases. Replacing a newer or unrecognized installation is blocked before extraction. The worker keeps process handles while the owner thread displays a themed question. Each question gets its own reply channel. A declined close cancels before commit. A retry repeats identity and file checks on the staged transaction. This avoids closing a player before setup has verified the replacement payload or applying consent to a different instance.

The ZIP includes a marker beside the same player. Resolve storage before opening the UI and retain that root for the process. An invalid marker, linked data root or failed write probe aborts portable launch. No engine command syntax, composition, renderer or shortcut precedence changes.

An alternative was a custom NSIS DLL plugin. This would add a native library and a separate pre-load trust boundary. A browser UI and a separate installer runtime would increase the offline requirements. Per-machine setup and forced closure would need broader permissions and risk other users' processes. See [maintenance](../RELEASE.md).
