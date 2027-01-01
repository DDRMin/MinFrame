# Dependencies and release gate

## Windows x64 beta

Use [SDK revision 2](https://github.com/DDRMin/MinFrame/releases/tag/sdk-mpv-5338090df-msvc-r2). The [reviewed manifest](../packaging/windows/sdk-audit.json) records each digest. Leave the historical target/audit and native/sdk-mpv-5338090df inputs untouched. From the project root use PowerShell to download and verify the SDK before staging.

```powershell
$dir = 'native/sdk-mpv-5338090df-msvc-r2'
gh release download sdk-mpv-5338090df-msvc-r2 --repo DDRMin/MinFrame -D $dir -p libmpv.zip -p libmpv-source.zip
python scripts/release_guard.py --sdk "$dir/libmpv.zip"
if ($LASTEXITCODE) { throw 'SDK verification failed' }
Expand-Archive -LiteralPath "$dir/libmpv.zip" -DestinationPath "$dir/mpv"
```

For packaging, use the [release guide](RELEASE.md). Older development records below apply to the reference SDK and pre-promotion trials only.

## r2 filter and assembly selection

[Release preflight](SDK-R2.md) records GPL notices that the r1 configure string missed. Do not distribute r1. The updated native build checks both the input dependency list and final map and preserves the 22 existing snapshot hashes.

## Independent private build · 2027-01-01

The [SDK input lock](../scripts/sdk/sources.json) applies only to the [private Windows x64 trial](SDK-QUALIFICATION.md). No change to the original approved runtime identity. The locked build uses native Clang/LLD, mpv 5338090df and FFmpeg 9.0.3 with GPL and nonfree disabled. Keep its incomplete source kit, archive and pin set separate. The Windows SDK shcore.lib import of GetDpiForMonitor accounts for the specific additional scaling API set in the package audit.

## Native evidence update · 2026-12-31

The [producer log review](NATIVE-AUDIT.md#producer-logs-recovered-on-2026-12-31) now connects the SDK to the amd64 image build, both BD-J archives and the logged FFmpeg configuration. Source and relinking review remains open. The SDK pins, runtime policy and installed components are unchanged. See the [qualification and GitHub checklist](RELEASE-READINESS.md).

## Packaging review · 2026-12-30

[ADR 006](decisions/006-windows-packaging.md) and the [release guide](RELEASE.md) govern local packages. The original optimized player imported VCRUNTIME140.dll. After static CRT linkage, dumpbin listed only allowlisted Windows imports and API sets for the player, DLL, both Rust hosts and both NSIS workers. The only bundled non-system DLL is still libmpv-2.dll. This verifies the direct import closure of these specific files. Dynamic driver loads, any delay-loaded feature on a clean image, CRT redistribution terms and compiler ISA flags require separate review.

The [NSIS fork](https://github.com/negrutiu/nsis/tree/65c631350b8de89aaf7cf66bacfb8d153da56005) is pinned at 3.13.7507.353. The AMD64 archive matched upstream SHA-256 `22da08f172a757c7e3bce05273250d535876487da2d96c4bb0767672a003fd75`. [Packaging](../scripts/package_windows.py) pins the compiler, its zlib library, AMD64 Unicode stub, uninstall resource and COPYING. Only the zlib stub is incorporated. No plugins, compiler binaries, 7-Zip, additional font files or external shaders are deployed. The supplied COPYING identifies zlib/libpng terms for NSIS and zlib and separate licenses for optional modules. The broader COPYING text is retained. No assertion of independent source reproduction.

[MinFrame notices](../THIRD_PARTY_NOTICES.md) and [the inventory](../LICENSES/rust/inventory.json) cover 39 locked registry packages. Six are direct, 32 transitive for Windows, and libc is lock-only. All offer MIT, with the additional Unicode-3.0 terms for unicode-ident. The [native audit](NATIVE-AUDIT.md) separates SDK evidence from unconfirmed components. [ADR 007](decisions/007-source-and-library-choice.md) records application licensing and local library choice.

The rolling SDK download returned 404 on 2026-12-30. The preserved local ZIP and contents verified successfully. A fresh CI machine needs an authorized source for those bytes. The release guard requires a separate reviewed record tied to the exact version and input digests.

The [input system](SHORTCUTS.md) reuses windows-rs, serde, TOML and the existing pinned libmpv command API. PotPlayer is a documentation reference only. No PotPlayer code, binaries, settings or assets are required.

## Native interface

The combined media picker uses the existing windows-rs package with `Win32_System_SystemServices` enabled for filesystem and folder attributes. The ripple uses the existing Direct2D and DirectComposition interfaces. No additional runtime files are required.

The Windows SDK x64 resource compiler embeds the [app icon](ASSETS.md) during the build. The runtime uses Windows Imaging Component to convert the embedded icon to premultiplied BGRA for Direct2D. No image decoder or other DLL was added to the package.

The Windows package now depends directly on the locked windows-core and windows-numerics packages for COM implementations and transforms. windows-rs features cover Direct2D, DirectWrite, DirectComposition, DWM, Windows.UI.ViewManagement, UI Automation and shell dialogs. The shared model enables TOML serialization. No change to the playback engine, native redistribution set or ISA baseline. [System font and icon inventory](ASSETS.md).

## Historical development pin

The upstream `git-release` package identifies a development snapshot from run `52123054167`, built from commit `5338090dfa2481ae6097ec998b514516c5bd3f7c`. The `-dev-g5338090df` suffix identifies the Git checkout, not a published stable 0.42.0 binary. Keep this exact reviewed build until a replacement passes the composition lifetime, output signalling, decoder and timing tests. The loader checks major API 2 and minor at least 7 as well as exact file identity. The validated runtime returned 2.7.

After staging, `python scripts/verify-engine.py` checks the offline ZIP before reading entries, compares archive, extracted SDK and staged DLL against the pins, and rechecks the release DLL as AMD64 PE32+. Optional `--archive` and `--sdk` accept trusted local paths. The Phase 3 check passed. The packaged build-details.md SHA-256 is `ccaa0b9421d40848f27f3086812070273c20f50bf8ff0db1379e486eb5b43435`. It lists GCC 16.2, Meson 1.12.1, Rust 1.100.1 and container `ghcr.io/ffmpeg-builds/ffmpeg-builds/win64-lgpl@sha256:5f6bea9ff6e81afcdda22c6d82f546d3a1aeec22260ed0794b01e2dc6c7e6716`. These identify the build environment. Full compiler flags, a reproducible rebuild and a complete linked-license inventory remain unverified. No dependency upgrade or upstream patch was made.

The installed x64 package matched the SHA-256 in [mpv-player release metadata](https://github.com/mpv-player/mpv/releases/tag/git-release) on 2026-12-27. The [exact ZIP](https://github.com/mpv-player/mpv/releases/download/git-release/libmpv-v0.42.0-dev-g5338090df-52123054167-x86_64-w64-mingw32-lgpl.zip) is a rolling development artifact and may expire. Never silently substitute a newer build.

| Input | SHA-256 |
| --- | --- |
| libmpv-v0.42.0-dev-g5338090df-52123054167-x86_64-w64-mingw32-lgpl.zip | `a59064a3426502267a8da1e02f70b9f1b87fd57497a18de928dd367e9edd4194` |
| libmpv-2.dll | `e09a64bea72838a051e621794e38b049434094981396a6b305a8b745634f2c33` |
| include/mpv/client.h | `ba4e134b75ad48ccda90c56292b04a5222b815795682bfb946300ab6edbbb12a` |

The ZIP is already at target/audit/libmpv.zip on the original machine. The header and DLL matched the archive byte for byte. [mpv source](https://github.com/mpv-player/mpv/tree/5338090dfa2481ae6097ec998b514516c5bd3f7c) reports v0.42.0-dev-g5338090df and client API 2.7 at runtime. The build inventory names [FFmpeg](https://github.com/FFmpeg/FFmpeg/tree/a37b4b5101bc0900e54d1d017bc31b345572cec7), libplacebo 7.420.0 and libass 0.17.5. Its x86_64-w64-mingw32 GCC 16.2.0 DLL works through the Windows C ABI with our MSVC executable. Only the DLL is staged locally. No JARs, import archive, command-line FFmpeg or external codecs are shipped.

For a fresh checkout obtain the exact official ZIP in a trusted directory, verify the archive with `Get-FileHash -Algorithm SHA256` before extraction, then run `scripts/stage.ps1 -Dll 'path\to\libmpv-2.dll'` after building. The script checks machine type and hash. Use the same -Dll argument with smoke.ps1. Keep a trusted copy outside Cargo output. If unavailable, builds and unit tests still work. Playback needs a reviewed replacement.

For updates compare build-details.md and [client.h](https://github.com/mpv-player/mpv/blob/5338090dfa2481ae6097ec998b514516c5bd3f7c/include/mpv/client.h), check exports, `dumpbin /headers` and `/dependents`, instruction baseline, script defaults, version, renderer lifetime and property behavior. Re-audit all components and retain source/build evidence. Update both loader and staging pins, rerun tests and repeat the physical display matrix.

## Rust and tools

Phase 2 adds windows-rs feature bindings for display configuration, D3D11, process and system information. No new runtime package is required. The installed mpv header SHA-256 still matches the pin. Keep the application manifest when changing build systems.

Cargo.lock pins the Rust graph. windows supplies native bindings. serde and toml constrain profile data. sha2 verifies the reviewed image. The local Gyan FFmpeg build and FFprobe are only for test fixtures. No optional profiler or Python runtime is an application dependency.

## Historical distribution blockers

- [mpv copyright](https://github.com/mpv-player/mpv/blob/master/Copyright) describes GPLv2+ by default and an LGPL path excluding GPL-only sources. The build flag and asset label alone are insufficient evidence.
- Check [FFmpeg's licensing guidance](https://ffmpeg.org/legal.html) for enabled libraries, GPL-only code, version 3 options and nonfree restrictions. A GPL build needs a compatible distribution strategy. Do not distribute nonredistributable builds.
- Review [libplacebo LGPL](https://github.com/haasn/libplacebo/blob/master/LICENSE), the [libass ISC notice](https://github.com/libass/libass/blob/master/COPYING) and all transitive notices. The local build-details.md includes many build packages and does not establish exactly what was linked.
- Before redistribution, inventory actual linked and bundled code, settle applicable versions, preserve notices, supply required corresponding source, modifications and build/relink materials, and review replacement and reverse-engineering rights. Follow [library replacement](LIBRARY-REPLACEMENT.md). A user-approved local DLL does not resolve static linkage obligations inside the library. Review codec patents and static runtime rights as well.

DDRMin chose GPL-3.0-or-later for original application code. Combined binary distribution awaits verification and separate approval.

## Standalone comparison only

The ignored benchmark directory used the [official x64 MSVC mpv ZIP](https://github.com/mpv-player/mpv/releases/download/git-release/mpv-v0.42.0-dev-g5338090df-52123054167-x86_64-pc-windows-msvc.zip). The downloaded archive matched the GitHub asset SHA-256 `22fa8b68f3c13b67aacc9b644177a6f9e2a79de6fbce66e16f33aeaf9c573626`. Verify that digest before extracting mpv.exe and vulkan-1.dll to target/phase2/standalone. The benchmark script checks both file hashes and x64 headers before comparison. The executable reported the same mpv revision, libplacebo 7.420.0 and FFmpeg 7bf528d. This is a separate reference player, never loaded or launched by MinFrame. Do not distribute this archive. If the rolling release expires, review a new comparator before changing the pins.
