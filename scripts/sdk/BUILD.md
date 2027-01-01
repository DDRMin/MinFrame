# Windows x64 libmpv SDK candidate

Private engineering kit for mpv 5338090dfa2481ae6097ec998b514516c5bd3f7c, SDK revision 2. Never publish this kit. The archive carries INCOMPLETE.txt until a separate review establishes source, licensing, relinking, baseline and playback qualification. SHA-256 checks establish identity only. Independent reproducibility is untested.

Use Windows 11 x64, PowerShell 7, VS 18 Build Tools x64 C++ with the Windows SDK and Visual Studio CMake and Ninja components, Git, 7-Zip x64 and native Python 3.12+ with pip. The local toolchain was MSVC 14.52.37025, SDK 10.0.28000.0, CMake 4.3.1-msvc1, Ninja 1.13.2, Python 3.15.3 and 7-Zip 26.06. The downloader pins LLVM 22.1.8, NASM 3.02 and Meson 1.13.1. Use a short trusted local path, a clean environment and at least 8 GiB free for one build including scratch space. Use a fresh shell for each build. No administrator rights or global package installation needed after prerequisites.

From the MinFrame checkout, fetch once, then disconnect and build. In a source kit start in build/ and copy the original sources/*.tar.gz into build/native/inputs instead of fetching them.

```powershell
pwsh -NoProfile -File scripts/download-sdk-tools.ps1
python scripts/sdk/prepare.py --fetch
pwsh -NoProfile -File scripts/build-sdk.ps1 -BuildId sdk-r2 -Jobs 6
```

The combined -Fetch switch is for clean runners. Missing snapshots or changed digests must fail. Recover exact bytes from the private cache if a hosting service recompresses an archive. Do not refresh the hashes just to get a build. Source archives include the upstream license and source headers. The Python integration writes Meson subproject files and builds mpv as a shared library with static dependencies. It leaves two documentation symlinks out of the Windows checkout. LuaJIT uses its static MSVC build through library creation, with generated sources retained. The shaderc fix resolves the glslang installation switch at configure time as in mpv CI. No standalone player, installer or SDK publication step runs.

Inspect native/sdk-r2/*.log, sc/, cross/, out/meson-logs, generated headers, compile_commands.json, mpv-2.dll.rsp and out/mpv.map. out/mpv-link.tar contains local toolchain libraries and paths. Keep it private. The private/ directory holds the candidate DLL, SDK, source kit, input SBOM, linker inventory and checksums. The map index associates object labels with candidate compiled sources. Resolve duplicate basenames against the actual symbols and retained archives.

The SDK ships libmpv-2.dll. Meson emits an import library for the original mpv-2.dll filename. Collection instead generates lib/mpv.lib from the 54 mpv exports with x64 MSVC lib.exe, links a small x64 client and checks the PE import without running the client. See evidence/client/ in the source kit. Verify all members before any test. Review the dependency and license attribution separately. The release guard must reject this kit.

Revision 2 explicitly excludes FFmpeg codecview (codec visualization) and perlin (a noise source). Their qp_table.c and perlin.c helpers carry GPL notices in the locked archive. The Meson integration also matches the upstream CONFIG_GPL exclusions for FLAC encoder and RemoveGrain assembly. FLAC decoding, the FLAC encoder and the C RemoveGrain filter stay enabled. MinFrame does not use either excluded filter. Verify the macros, link map and ffmpeg-inputs.json. That file records hashes of source candidates and build dependencies from the snapshot. A notice screen cannot classify every license or establish redistribution rights.

In the source ZIP, CHECKOUT and PROFILE replace the local checkout and user profile roots in evidence files. Raw files and their original hashes remain private. Verify the packaged evidence against SOURCES.json. Replay the build from the input snapshots and scripts, since the logs reference the original machine. Preserve upstream notices and review generated data and toolchain terms separately.
