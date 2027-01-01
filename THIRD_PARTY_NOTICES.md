# MinFrame third-party notices

MinFrame application code © DDRMin and contributors, GPL-3.0-or-later. See LICENSE and ARTWORK.md for the separate CC0 dedication. Third-party copyrights and terms continue to apply.

## Rust and installer

LICENSES.zip includes the LICENSES directory. rust/inventory.json identifies every Cargo.lock registry package, direct or transitive status, version, archive SHA-256, upstream URL, declared license and paths to unaltered notices. Rust-licenses.txt is a convenient concatenation. The six direct dependencies are serde, sha2, toml, windows, windows-core and windows-numerics. For these and transitive packages use MIT where offered, retaining both texts when dual licensed. For unicode-ident also retain Unicode-3.0. The archive includes the Rust toolchain's library copyright report, version and license files. The Windows SDK, installed fonts and OS libraries remain system components. The runtime is statically linked.

The installer uses the [AMD64 NSIS fork](https://github.com/negrutiu/nsis/tree/65c631350b8de89aaf7cf66bacfb8d153da56005) 3.13.7507.353, © 1999–2026 contributors. The worker uses the Unicode stub and zlib compression, under the zlib/libpng terms. See NSIS-COPYING.txt for full terms including optional components. No NSIS plug-ins, compiler, 7-Zip or WinGet runtime are included. The portable archive carries the same notices for convenience.

## Native libraries

In LICENSES.zip the SDK licenses below are under LICENSES/native/r2. Other historical native notices are retained for reference. For user library changes see LIBRARY-REPLACEMENT.md.

This product uses mpv and libraries from the FFmpeg project under the GNU Lesser General Public License. The combined libmpv library is distributed under LGPL version 3 or later, without warranty. The license texts are in licenses/ffmpeg/COPYING.LGPLv3 and COPYING.GPLv3. The LGPL permits modification and reverse engineering for debugging modifications. The MinFrame application is distributed under GPL version 3 or later.

[Download the complete source and build instructions](https://github.com/DDRMin/MinFrame/releases/download/sdk-mpv-5338090df-msvc-r2/libmpv-source.zip). See SOURCES.json for versions and origins and BUILD.md and RELINK.md for rebuilding or replacing library components. The original sources preserve upstream copyrights. The r2 Windows integration changes are provided in build/scripts/sdk, including the FFmpeg Meson configuration, filter exclusions and x86 dispatch changes described in BUILD.md.

This software is based in part on the work of the Independent JPEG Group. The MinFrame build does not change FFmpeg's libavcodec/jfdctfst.c, jfdctint_template.c or jrevdct.c. Retain their original copyright, modification and warranty notices.

Portions of this software are copyright © 1996–2026 The FreeType Project (https://freetype.org/). All rights reserved. See licenses/freetype/docs/FTL.TXT.

The licenses directory includes the following upstream terms and credits.

- mpv (LGPL selection, see Copyright and individual client header terms), FFmpeg (LGPL v3 or later), FriBidi and libplacebo (LGPL). The upstream archives also contain files outside the selected build.
- libass (ISC), Little CMS, LuaJIT, HarfBuzz and fast_float (MIT, with separate Unicode data terms), libunibreak and zlib (zlib terms), libpng (libpng license), dav1d (BSD).
- shaderc, SPIRV-Tools and SPIRV-Cross (Apache 2.0, with additional file notices), SPIRV-Headers and Vulkan-Headers (MIT where offered), glslang (see its multiple notices including the Bison exception). Jinja and MarkupSafe (BSD) are used for generation.

System libraries and development tools retain their respective terms. No separate Microsoft redistributable or developer tools are supplied.
