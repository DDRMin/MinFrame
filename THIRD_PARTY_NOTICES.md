# MinFrame third-party notices

MinFrame application code © DDRMin and contributors, GPL-3.0-or-later. See LICENSE. See ARTWORK.md for the separate CC0 dedication. Third-party copyrights and terms continue to apply. This development package has an incomplete native redistribution review. Keep binaries local, including the SDK.

## Rust and installer

LICENSES.zip includes the LICENSES directory. rust/inventory.json identifies every Cargo.lock registry package, direct or transitive status, version, archive SHA-256, upstream URL, declared license and paths to unaltered notices. Rust-licenses.txt is a convenient concatenation. The six direct dependencies are serde, sha2, toml, windows, windows-core and windows-numerics. For these and transitive packages use MIT where offered, retaining both texts when dual licensed. For unicode-ident also retain Unicode-3.0. The archive includes the Rust toolchain's library copyright report, version and license files. The Windows SDK, installed fonts and OS libraries remain system components. The MSVC static runtime redistribution review remains open.

The installer uses the [AMD64 NSIS fork](https://github.com/negrutiu/nsis/tree/65c631350b8de89aaf7cf66bacfb8d153da56005) 3.13.7507.353, © 1999–2026 contributors. The worker uses the Unicode stub and zlib compression, under the zlib/libpng terms. See NSIS-COPYING.txt for full terms including optional components. No NSIS plug-ins, compiler, 7-Zip or WinGet runtime are included. The portable archive carries the same notices for convenience.

## Multimedia engine

The player dynamically loads libmpv-2.dll. The SDK archive and selected DLL have separate hashes in sdk-audit.json. See build-details.md for upstream checkouts and the reported build environment. LICENSES/native includes preserved upstream notices, including the ISC client headers. Some notices cover build inputs or alternative configurations. Their presence does not mean the corresponding code is in the DLL.

- [mpv](https://github.com/mpv-player/mpv/tree/5338090dfa2481ae6097ec998b514516c5bd3f7c) uses the LGPL configuration. See mpv/Copyright.txt for the conditions, LICENSE.LGPL and LICENSES/LGPL-2.1.txt.
- [FFmpeg](https://github.com/FFmpeg/FFmpeg/tree/a37b4b5101bc0900e54d1d017bc31b345572cec7) is statically built into the engine. libavcodec, libavdevice, libavfilter, libavformat, libavutil, libswresample and libswscale identify as LGPL version 3 or later. See LICENSES/LGPL-3.0.txt, LICENSE and native/FFmpeg.
- libplacebo 7.420.0 and libass 0.17.5 provide rendering and subtitle support. libass's ISC-style notice is included for the release snapshot. Confirm the exact builds and all bundled code before distribution.
- Additional source notices cover LuaJIT (MIT), MuJS (ISC), libarchive (BSD and file-specific terms), libsixel (multiple notices), uchardet (multiple licensing options), subrandr (MPL 2.0), C++/WinRT, winmd and windows-rs. The subrandr lock inventory maps crate notices by content hash. The ffbuild folder preserves notices recovered from the build prefix. The candidate directory includes the AOM BSD-style terms and patent license, librist BSD terms, OpenCORE AMR Apache 2.0 text and additional build inputs. It also includes possible dependency licenses and patent files for review, including AMD AMF standards exclusions and V-Nova licensing information. It cannot identify the exact linked versions. This software uses the FreeType project (https://freetype.org/). See candidate/freetype for its license options and attribution requirements.

See LIBRARY-REPLACEMENT.md for using your own compatible build. Modification and reverse engineering to debug library changes are allowed. Application source and notices alone do not provide the missing native source, patch, build and relinking materials. No corresponding-source offer is made by these links. See docs/NATIVE-AUDIT.md in the application source for unresolved items.
