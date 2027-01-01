# Private Windows x64 SDK qualification · 2026-12-31 to 2027-01-01

**Withdrawn from release consideration.** A subsequent [r2 review](SDK-R2.md) found a mismatch between the FFmpeg license string and two linked files. Retain this record as historical evidence only. Do not use the r1 tag or upload procedure. The owner has skipped physical HDR and clean Windows VM tests for the first beta.

**Hold distribution and adoption.** Keep MinFrame at 0.1.1-dev. The working application, official packaging inputs and runtime trust pins still use the preserved private development reference. No review file, publication, repository change on GitHub or version tag was authorized. The installer and portable described here are local trials only.

## Selection and evidence

[ADR 009](decisions/009-native-sdk.md) records the final assessment and alternatives. Two original SDK copies, their 11 members and the three jobs match the existing record. No equivalent of a verified linked component graph with matching cached and patched sources was found. Keep both archives, all recovery inputs, logs, backup and [original audit](NATIVE-AUDIT.md) intact. Reopen that investigation only for decisive evidence.

The new kit uses the same mpv 5338090dfa2481ae6097ec998b514516c5bd3f7c. Its archive build reports v0.42.0-UNKNOWN. The lock and DLL digest identify the build. Both clients report API 2.7 and have identical client.h. The [22-entry lock](../scripts/sdk/sources.json) gives exact commits, HTTPS origins, archive digests and provisional license choices. Every source SHA-256 and tar revision is checked before extraction. [Build instructions](../scripts/sdk/BUILD.md) give tools and commands. Use Windows x64 Clang 22.1.8 targeting x86_64-pc-windows-msvc, LLD, NASM 3.02, Meson 1.13.1, CMake, Ninja and VS x64 tools. The clean build tree used 1,768,585,536 bytes, plus about 0.56 GB of downloads. Reserve at least 8 GiB free for a single SDK build, more for multiple trees, Rust and retained logs.

[FFmpeg releases](https://ffmpeg.org/download.html) list 9.0.3 on the 9.0 branch and a newer 9.1 line. The selected Meson port at 7bf528d53d51e54ffa1682d5e0655b53cceea8f5 builds the former and replaces the reference a37b4b5 snapshot. Compared regular file contents against upstream n9.0.3 commit 76c070aa057b590b75343e848f8b98b03c496572, codeload SHA-256 65f6c555fca9cb5276e0d6775272b98678959786769d7cd1b151709d14aa685f. All 10,426 upstream files were present. Only .gitignore differed. There are 61 added files, including the Meson integration and a checkasm source. Keep the comparison in native/ffmpeg-diff.json. Review the [upstream security record](https://ffmpeg.org/security.html), intervening fixes and branch support again before adoption.

Other configured versions include libplacebo 7.420.0, libass 0.17.5, dav1d 1.6.0, FreeType 2.15.0, HarfBuzz 15.2.0, FriBidi 1.0.18, Little CMS 2.20, libpng 1.8.0, libunibreak 8.0.1 and zlib 1.4.0.1. Pin LuaJIT, shaderc, glslang, SPIRV-Tools, SPIRV-Headers, SPIRV-Cross, Vulkan-Headers, fast_float, Jinja and MarkupSafe by the exact commits in the lock. Shader dependencies use upstream CMake. Archive the generated Meson integration, static LuaJIT recipe, build scripts and compilation databases with each build.

### Evaluated r1 files

Use only the following set in the ignored directory `native/c/r1/`. Earlier experimental archives and clean rebuilds have other digests. Validate all entries in SHA256SUMS.txt and the inner manifests. No signed attestation exists.

| File | SHA-256 |
| --- | --- |
| libmpv-2.dll | `1fe90c9b687f1a69d201376f7a1e804e206e0594cbf260b61059aed5d7aca0d2` |
| libmpv.zip | `3569967be42564f861672f362c8bb0bf794f939dfbbc4577f1f2c92576eb3f98` |
| libmpv-source.zip | `90dc39f980c7048a4e6cab174623679217742d004ff3936a409db3fe2f6f2443` |

The 44,652,032-byte DLL passed AMD64 PE32+, direct dependency and required export checks. The Windows SDK shcore.lib resolves GetDpiForMonitor through api-ms-win-shcore-scaling-l1-1-1.dll. Only this exact additional API-set name was reviewed. The initial import library targeted mpv-2.dll. Collection now generates lib/mpv.lib for libmpv-2.dll and links an x64 probe against the client header. Its import table confirmed mpv_client_api_version and the intended DLL name. The application itself uses explicit verified dynamic loading. Review other exported symbols, including CRT names, before promotion.

The SDK has nine verified members. The private source ZIP has 168 entries including the 22 original snapshots, 88 notice material files, integration scripts, a CycloneDX input inventory, link evidence, build logs and instructions. Both ZIP integrity tests passed. The first build was iterative. See evidence/iterations for earlier logs including failed attempts, and build.log for the final link. A build without LuaJIT failed the load-scripts safety option. Keeping LuaJIT restored startup without relaxing configuration.

LLD captured 233 objects, 16 .a files, 40 .lib files, one resource and a response file. The full private reproduction tar stays under native/c/out because it contains local Microsoft inputs. The map and link hashes are in sdk-audit.json. The map has 3,653 distinct object labels. The source index records 490 Windows SDK/CRT labels, 67 LuaJIT recipe labels, 3,092 single source candidates and four ambiguous shader archive basenames. Both candidates for each ambiguous label are retained. Comparing external text symbols unique within each pair using llvm-nm and the map identified both SPIRV-Tools opt and val sources for basic_block (16 and 10 matches), function (25 and 90) and instruction (55 and 4). For disassemble, 28 unique symbols matched SPIRV-Tools and zero matched glslang. Keep both source trees. See native/c/shader-objects.json. Distinct labels can collapse multiple objects. libass absorbs libunibreak. FreeType absorbs PNG and zlib. Do not infer library absence from the final archive list. The clean offline build with BuildId clean-r1 passed the same feature and link checks and had the same label set and byte length. Its DLL SHA-256 began 41c15f9f. 54,900 bytes differed, including code and data. No bit-for-bit claim.

[Local relinking](../scripts/sdk/RELINK.md) verified all 291 entries, replaced zutil.c.obj inside libfreetype.a with a freshly compiled modified source and replayed LLD. The marker reached only the new DLL, SHA-256 96ebd49e73f5408085693e4f378b0bed9e12082cf1f6b21ea219bdd98681586f. Architecture, imports, exports, temporary user approval, VP9 seek and EOF passed. The temporary digest was absent afterwards.

### Source kit verification

Extracted only build/ and sources/ from the final r1 source ZIP into native/k, supplied the verified tool cache and ran the offline wrapper with BuildId r and ten jobs. No original object files were supplied. The rebuild passed AMD64, configuration, linker inventory, client link, archive and source checks. The input SBOM and map-sources.json digests matched r1. DLL SHA-256 was 900e36455b3712b164454039a8bcc8eccfda504076a0c1430e7253ed7ec6c486. As a second modification exercise, saved the original outputs under initial/, changed zutil.c and used Ninja to rebuild from source. The marker reached the modified DLL only. SHA-256 was 50b4d1176c430f5022113595bef96a83dfb5fe75044e0a68d39b29794b773989. Both DLLs passed isolated VP9 playback, confirmed seek and EOF. Both temporary approvals were removed. This demonstrates a source rebuild and modification on the same Windows host. It does not verify every license obligation or independence from installed build tools.

The clean native Ninja log contained 81 warnings including deprecated declarations, undefined feature macros, enum conversions and a DXGI format-name switch. Keep them for review. The Rust Clippy gate remains warning-free.

### Open review

FFmpeg reports LGPL version 3 or later. The gate checks version3 on and GPL, nonfree, x264, x265 and FDK off. It also checks the mpv non-GPL selection and named exclusions against the map. Review [license leads and attribution](../scripts/sdk/NOTICES.md) against actual selected code, bundled data, generated code, nested notices, compiler/runtime exceptions, MSVC redistribution terms, any required relink material and patent issues. Complete a file-level decision record before replacing INCOMPLETE.txt. The SBOM describes inputs and excludes generators from required runtime scope. It cannot establish closure. Redact machine-specific paths in public derivatives while preserving original records privately. Confirm the source kit in a separate clean environment. Confirm baseline dispatch on older Intel and AMD processors. No global advanced ISA request appeared in the checked command databases. Optimized assembly is present.

Compare original producer_logs.mpv_features with the candidate FULLCONFIG in build-details.md. Features absent from this build include AMF, CUDA, ffnvcodec, GL/DX interop, iconv, uchardet, subrandr, libarchive, libbluray, libcurl, SDL2, sixel, VAAPI, VapourSynth, Vulkan, SMTC, zimg, C plug-ins, JavaScript and the standalone player. MinFrame uses D3D11/WASAPI and disables external configuration and scripting. Legacy subtitle encodings, shaping, fonts, uncommon codecs, audio layouts, disc and archive content need specific review. Audit FFmpeg component differences beyond the four accelerated codecs. Do not assume equivalence from successful startup.

## Paired playback

[Player, DLL and media hashes, samples and timing](../benchmarks/sdk-r1.json) identify this test. A is the original 134,612,992-byte DLL and B is r1. Local Ryzen AI 7 350 / Radeon 860M, Windows 11, 2880×1800 desktop, 120 Hz reported, 175% scaling, 10 bpc, HDR disabled. Same optimized player, local synthetic inputs, isolated preferences, no Phase 3 files reused for output. Playback was windowed at 1096×668 after resize. The 4K dimensions refer to decoding. The first two columns below are measurements, with no speedup or equivalence claim.

| Metric | A | B |
| --- | ---: | ---: |
| First AVC elapsed to restart, ms | 6626 | 2992 |
| Median of all six launches, ms | 653.5 | 506.5 |
| Median of subsequent five, ms | 630 | 501 |
| VP9 confirmed seek median, six runs, ms | 51.207 | 50.973 |
| Long HEVC open to restart, ms | 131 | 205 |
| Mean CPU, % of logical machine | 0.7508 | 0.7488 |
| GPU 3D engine mean, % | 20.0812 | 21.4078 |
| Working set mean, MiB | 249.69 | 247.09 |
| Private bytes mean, MiB | 623.58 | 625.85 |
| Long HEVC presents | 5744 | 5750 |
| Long HEVC decoder / renderer drops | 0 / 0 | 0 / 0 |
| Mean player presentation interval, ms | 16.722 | 16.722 |
| Peak sampled absolute A/V offset, ms | 0.069 | 0.076 |

Six alternating launch pairs. First launches had uncontrolled caching. Seek runs cycled Balanced, Performance and Battery Saver twice per library. Sequential playback ran B then A once each. CPU, memory and GPU rows cover 84 interior samples per side during about 96 seconds of 3840×2160 Main 10 at nominal 60 fps. CPU is normalized by logical processors. Video Codec Engine reported values above 100% including extreme outliers on both runs. Discard this entire counter. No valid separate decode percentage was available. Keep raw CSVs in target/sdk-ab-dzpz90px for diagnosis.

Both completed AVC, Main 10, HDR10, HLG, AV1, VP9, software fallback, short 4K60 and sustained 4K60 in order. Hardware inputs selected native D3D11VA with gpu-next and D3D11. Software input selected no acceleration. Each had one renderer drop on the short HEVC clip and zero decoder drops throughout. Both reported WASAPI, AAC stereo at 48 kHz on the long clip, working speed change, paused seek, session recreation, track selection, different screenshots with and without subtitles, presets, stop and close. These tests do not verify audible quality or broad subtitle compatibility.

Both saw the known [composition output lookup error](DISPLAY-QUALIFICATION.md#the-remaining-upstream-error) and then the G22 P709 success record. Both selected 10-bit format 24. PQ and HLG both targeted BT.709 gamma 2.2 with automatic mapping in SDR. This verifies configuration only. Physical HDR, near-black detail, highlight clipping, ICC response and perceptual parity remain unverified.

### Presentation is an open issue

Earlier signed AMD PresentMon traces often captured only one displayed event. They cannot compare visible cadence. Repeated with only the PID-owned timing window held above other windows without activation, using the same six-second HEVC60 media. Both recorded composed flip. The Phase 3 analyzer drops the first and last half second for steady-state statistics.

| ETW metric, target/sdk-ab-4qo2hix3 | A | B |
| --- | ---: | ---: |
| Mid-clip dropped / submitted | 59 / 289 | 60 / 290 |
| Between presents p50 / p95 / p99, ms | 16.620 / 17.026 / 17.101 | 16.638 / 17.045 / 17.120 |
| Display change p50 / p95 / p99, ms | 20.929 / 23.258 / 24.267 | 21.022 / 23.037 / 24.614 |
| Visible intervals above 1.5 frame times | 0 | 2 |

The player submitted near 60 fps. ETW recorded substantially fewer displayed frames on both builds. Do not infer smooth physical 60 Hz delivery from player counters. Recheck on an unobstructed local desktop with fixed refresh, identical power state, scaling, window size, compositor mode and repeat order. Investigate the two longer candidate intervals. Repeat with full screen and a longer trace, then measure battery drain and thermal behavior separately.

## Local Windows packaging

The disposable clone under `native/app-trial` is based on ad88147. Its inventory explicitly records dirty=true. Trial changes pin the exact DLL in loader.rs and stage.ps1, set archive/member pins in verify-engine.py, include the corrected SDK tooling, replace the trial audit and add candidate notices and license material. The trial keeps status blocked. All 88 candidate notice files matched across the SDK source, application source and portable license archive. Both checksum lists, the packaged DLL and the SDK audit were reverified. The original checkout and old backup retain their runtime choices. No installer implementation, visual or application version changed. Use only the final private `native/app-trial/target/dist/` and its SHA256SUMS.txt.

| 0.1.1-dev x64 file | SHA-256 |
| --- | --- |
| Setup | `98cd4f6af3c95ea6caeb7cb55aa023de6f71cec45f55e4bb318bbd5565fa1f56` |
| Portable | `937a34ec5bdf0093e6150ed8015d377bd0bc2163e619bf5b7bc41c54c756fe3e` |
| Application source | `6bb687401d65baa7575aaad3afd630929710200fb4522e627857c7fdbd70549e` |
| Inventory | `97de3c12cb26c8dc6e232bd2494ee1eefc16ab86a7b46a84f98f83f416f168b5` |

The separate private SDK source ZIP stays outside the app dist. Release mode is prohibited. WinGet validated all three preview manifests against the candidate installer hash. No hosted validation, catalog submission or installation via WinGet occurred. The previous 0.1.0-dev setup was locally built from bd8ef01 with SHA-256 9975ecbd367b73ee56369be1ea0a665d98d3a333f982acdccad098e943cc8e05.

Four guarded per-user tests passed on the local Windows desktop. Silent installation, silent upgrade, interactive installation and interactive upgrade each finished with uninstall and clean reinstallation checks. Tests covered Unicode paths, shared binary and documentation hashes, icons, x64 setup and removal, 39 crate archives, shortcuts and opt-in registration, path rejection, refusal to remove unknown files, intermediate rename recovery, repair and settings retention. Interactive tests exercised cancellation, concurrent setup, locked files, version conflicts, user confirmation and targeted close while another portable player stayed running. Both installed and portable AVC/AAC playback reached EOF. Missing and malformed portable DLLs were rejected. A final independent clean check found no remaining installation or shortcuts.

The normal build passed rustfmt, locked check, all-target Clippy with warnings denied, 68 Rust tests and debug/release PE checks. The one ignored accessibility test passed separately against both builds. Environment checks, 24 Python tests, 39 locked crate notices, reference engine verification, reference smoke, actionlint and PowerShell parsing passed. Both exported PNG digests matched across A and B for the same subtitle mode, and differed between modes. The tests did not establish perceptual fidelity.

## Recheck on the Radeon and OLED

1. Keep a separate backup. Use the same local fixtures, no sensitive media and a clean profile. Verify both SHA256SUMS.txt lists, AC power, Windows HDR status, refresh, scaling, driver and display mode. Close other graphics workloads. Run from the project root after staging the normal reference build. Each comparison temporarily authorizes a single hash and path. The last command uses AMD's signed x64 PresentMon and briefly raises only the test window. Avoid interacting with it.

```powershell
$dll = 'native/c/r1/libmpv-2.dll'
$pin = '1fe90c9b687f1a69d201376f7a1e804e206e0594cbf260b61059aed5d7aca0d2'
if ((Get-FileHash $dll).Hash -ne $pin) { throw 'Stop and verify the build' }
python scripts/compare_sdk.py $dll --sha256 $pin --pairs 12 --sustained
python scripts/compare_sdk.py $dll --sha256 $pin --desktop-only
```

2. Save each unique target/sdk-ab-* directory and review both results.json and the raw logs. If forcibly interrupted, inspect the exact trial path first. Only for a remaining trial approval use `python scripts/user_libmpv.py --revoke --sha256 $pin`. Do not overwrite unrelated user approvals.
3. Compare the verified candidate portable and original player on [the display matrix](DISPLAY-QUALIFICATION.md). Repeat SDR, HDR10, HLG and 10-bit ramps with Windows HDR off and on, using windowed and full screen. Require the PQ success log, BT.2020 PQ target and correct SDR white when HDR is on. Check near blacks, highlights, gradients, color accuracy, monitor migration and HDR toggles. Save measurements with the display settings. Never infer light output from the swap chain alone.
4. Compare all profiles, audible sync, track changes, embedded fonts, ASS shaping, SRT, legacy encodings, chapter and file transitions, seeks and speed. Include long AV1/HEVC 4K60 runs, performance on battery and actual energy consumption. Check Narrator, scaling and reduced motion. Repeat on Intel and an older baseline x64 machine.
5. Run the [VM matrix](RELEASE.md#test-matrix) on a fresh Windows 11 x64 snapshot for offline operation, power interruption, UAC boundaries, Explorer defaults and removable storage. This is a per-user installer. No machine-wide installation was performed. Repeat with release mode only after all approvals. Test actual WinGet installation and upgrade only after a separately approved stable release.

## Release controls and future owner procedure

The separate [native workflow](../.github/workflows/sdk-check.yml) is manual, restricted to main in the upstream repository, read-only and ephemeral. There is no SDK or application upload step, release environment, retained artifact or publishing permission. The [application workflow](../.github/workflows/release-windows.yml) still fetches the exact approved SDK by URL and digest. Manual dispatch cannot upload or publish. Tag, version, ancestry, approval history, six draft assets and digest checks remain. Publication also checks for exactly the expected reviewer, v* tag policy and a boolean false for administrator bypass. GitHub documents Actions read for [environment lookup](https://docs.github.com/en/rest/deployments/environments#get-an-environment) and [deployment policy lookup](https://docs.github.com/en/rest/deployments/branch-policies#list-deployment-branch-policies). No new token scope was added.

Offline publication simulation accepted the valid fixture and rejected bypass enabled, bypass missing, a branch pattern, a different reviewer and a changed asset digest. Local SDK staging refused the incomplete review. A simulated dispatch rejected v0.1.1-beta.1 for version mismatch and v0.1.1-dev because local HEAD is ahead of origin/main. No successful hosted rehearsal is claimed.

### Owner checks now

1. Open [Environments](https://github.com/DDRMin/MinFrame/settings/environments) → windows-release. The read-only check found sole reviewer DDRMin (141545447), self-review allowed and only v* tags, with **administrator bypass still enabled**. Uncheck **Allow administrators to bypass configured protection rules** and save. Retain required approval and tag scope.
2. Open [Rulesets](https://github.com/DDRMin/MinFrame/settings/rules). The last API check reported all four active, empty bypass lists and current_user_can_bypass=never. Earlier results showed a repository role 5 exception on three rules. Resolve the difference in the owner UI before tagging. Confirm that only the authorized creator can create sdk-* under 30923290 and v* under 30923371. Empty bypasses on a creation restriction can prevent intended creation. Never permit bypass of update, deletion or force-push protections in 30923325 or 30872559. The latter still duplicates Restrict creations. Remove that duplicate only after confirming the dedicated v* creation protection is active and effective. Protect main, which still reports unprotected.
3. In Settings → General → Releases verify **Enable release immutability**. In Actions → General verify read-only defaults. In Secrets and variables → Actions → Variables check that MINFRAME_SDK_URL and MINFRAME_PUBLICATION_TAG are absent. All three API reads returned 403. No settings changed.

### Only after qualification, review and separate upload authorization

Reserve `sdk-mpv-5338090df-msvc-r1` for this build family. Use a new suffix for a superseding revision. Never reuse or overwrite a published tag. The current private source bundle, including INCOMPLETE.txt and local paths, must never be uploaded.

1. Close the findings above, prepare complete reviewed sources and notices, verify a clean rebuild and rerun playback and package qualification for the final hashes. Preserve native/sdk-mpv-5338090df. In a reviewed promotion commit, assign the new pair its own native/sdk-mpv-5338090df-msvc-r1 directory. Update SDK_URL, all native source and backup paths, verifier, loader, staging, inventory, license texts and tests together. Keep historical evidence and Rust crate fallback paths separate. Complete the SDK-specific [review procedure](RELEASE.md#repository-setup-and-first-official-release) including sdk-review.md and sdk-approval.json. Require the application review separately.
2. On the exact reviewed commit run `python scripts/stage_sdk_release.py`. Require all eight files in the new release directory. Keep the SBOM, link inventory, map, provenance, build scripts and applicable patches inside libmpv-source.zip. Check every digest and inspect all ZIP members. Stop on any discrepancy.
3. With explicit authorization for this SDK only, use GitHub Releases → Draft a new release. Choose the protected SDK tag on the exact reviewed commit and title it **MinFrame native SDK · mpv 5338090df · Windows x64 MSVC r1**. Leave latest application release disabled. Attach exactly libmpv.zip, libmpv-source.zip, BUILD.md, RELINK.md, NOTICES.md, SOURCES.json, sdk-audit.json and SHA256SUMS.txt. Save as draft. Verify tag target, all uploaded digests and downloaded files against the local list. Publish only after owner approval. Verify published immutability and download both ZIPs again.
4. Only then set the repository variable MINFRAME_SDK_URL to `https://github.com/DDRMin/MinFrame/releases/download/sdk-mpv-5338090df-msvc-r1/libmpv.zip`. This proposed value is inactive. The current application deliberately refuses it. Keep MINFRAME_PUBLICATION_TAG absent. Rehearse the exact approved application version on main with manual Windows release dispatch before considering a separate application release. No WinGet submission for development or beta builds.
