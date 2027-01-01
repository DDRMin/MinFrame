# Modify and relink privately

For an automated local test run the following in a fresh shell after the original build. This uses the retained private LLD reproduction archive, which includes toolchain files and is excluded from the source kit.

```powershell
. ./scripts/sdk/env.ps1 native/sdk-r2
python ../../scripts/sdk/relink.py
```

The test checks the original archive and DLL, extracts and verifies each input in a fresh relink directory, builds a changed copy of zutil.c and replaces its object in libfreetype.a. The map identifies that archive as the provider. LLD replays response.txt. Check the marker in the new DLL and its architecture, exports and imports. This exercise covers one absorbed member. Repeat the playback and library replacement checks after any modification.

For source-only modification, reproduce the original build using BUILD.md with a new BuildId. Preserve the original tree. In the second directory change the desired source after verified extraction. For example, edit the return text in mpv/subprojects/zlib/zutil.c in zlibVersion while retaining the first digit. Record a patch and mark changes. The Meson command below recompiles changed objects and relinks the DLL. Keep existing security options, architecture and the libmpv C ABI.

```powershell
. ./scripts/sdk/env.ps1 native/sdk-r2
ninja -C out -d keeprsp -v mpv-2.dll
Get-FileHash out/mpv-2.dll
```

For CMake changes rebuild the relevant shader archives using ../../scripts/sdk/shaders.ps1. For LuaJIT rerun ../../scripts/sdk/lua.ps1 on a clean source copy. Force a new link after external library changes by staging in a fresh build or updating the timestamp of an mpv input before running Ninja. Check the changed object and resolution in the map. Check DLL bytes and the actual changed behavior. Keep any modified distribution separate with its own sources, patches, notices and inventory. The original locked archive hashes cannot describe your modified build.

The MinFrame repository contains scripts/check-x64.ps1, scripts/user_libmpv.py and docs/LIBRARY-REPLACEMENT.md. Copy a personally reviewed DLL under the exact name libmpv-2.dll beside an isolated player and use the explicit local approval procedure there. Revoke after the test. Never replace the development DLL or use a global search path. Rebuilding, modification and reverse engineering for debugging library changes are permitted.
