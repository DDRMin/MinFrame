# Windows release preflight · SDK r2

DDRMin requested publication, skipping physical HDR correctness and clean Windows VM qualification. Both are recorded as **skipped**. The workspace now targets v0.1.1-beta.1. The [SDK review](../packaging/windows/sdk-review.md) and [application review](../packaging/windows/review.md) supersede the historical preflight below. No permission to change GitHub administration or submit WinGet manifests is implied.

## Why r1 was withdrawn

The [original measurements](SDK-QUALIFICATION.md) remain useful, but the original r1 DLL and packages must stay private. The FFmpeg build declared LGPL version 3 or later, with CONFIG_GPL and CONFIG_NONFREE both zero. A follow-up inspection of 3,100 source candidates behind the map found 3,083 paths in the input snapshots and 17 generated files. Two linked FFmpeg files carry GPL-2.0-or-later notices. Their symbols in the r1 map were ff_qp_table_extract in libavfilter/qp_table.c and ff_perlin_init and ff_perlin_get in libavfilter/perlin.c. The header qp_table.h carries the same notice. The third GPL reference came from glslang_tab.cpp, which carries the Bison parser skeleton exception. The issue with r1 is the conflict with the represented license selection. GPL software is allowed in MinFrame.

The r1 Ninja dependency database also included libavcodec/x86/flac_dsp_gpl.asm and libavfilter/x86/vf_removegrain.asm. Neither basename appeared as an object in the final map. The pinned Meson port requests them even when upstream Makefiles would omit them. See the [FLAC encoder rule](https://github.com/FFmpeg/FFmpeg/blob/76c070aa057b590b75343e848f8b98b03c496572/libavcodec/x86/Makefile#L162-L165) and [RemoveGrain rule](https://github.com/FFmpeg/FFmpeg/blob/76c070aa057b590b75343e848f8b98b03c496572/libavfilter/x86/Makefile#L53-L56).

## r2 changes

The [integration script](../scripts/sdk/configure.py) removes those assembly inputs, restores the upstream RemoveGrain initialization guard and disables the codecview visualization and perlin noise generator. These diagnostics are unused in the player. FLAC decoding and encoding and the C RemoveGrain implementation stay enabled. The 22 source snapshots, D3D11 display path and application remain unchanged. The manual compiler workflow follows the new sdk-r2 build directory.

[Collection](../scripts/sdk/collect.py) verifies the generated options and rejects the old helper names and symbols. It cross-references map candidates with Ninja dependencies, checks the source headers in the locked archive and records individual FFmpeg source digests. This is a targeted notice screen. It does not prove that all code, headers, third-party data and generated content have compatible terms. Preserve the raw local evidence separately. Packaged evidence uses placeholders for the checkout and user profile roots.

## Historical preflight before promotion

The SDK review must cover actual member and source hashes, relinking, notices and baseline CPU support. Confirm the toolchain entitlement under [Microsoft Build Tools 2026 terms](https://visualstudio.microsoft.com/license-terms/vs2026-ga-diagnostic-buildtools/). The local installation reports Build Tools 2026. That inventory alone cannot establish the applicable license. The [deployment guidance](https://learn.microsoft.com/en-us/cpp/windows/deployment-in-visual-cpp) distinguishes static runtime linkage from deploying separate DLLs. Keep the private LLD replay archive containing MSVC objects out of all releases. Consult the [redistribution list](https://learn.microsoft.com/en-us/visualstudio/releases/2026/redistribution) for any separately supplied Microsoft files.

For the first beta only, the release guard accepts the owner's two skips with the exact r2 DLL, both offline_vm and physical_hdr set to the string `skipped`, local_install_and_upgrade set to true after testing, the normal DDRMin review and all other required evidence. The release notice must contain the following sentence.

> Physical HDR and clean Windows VM qualification were skipped for this beta.

No passing result is inferred. Stable versions, other prereleases and other DLLs retain the offline VM requirement. This exception cannot supply missing SDK or application review records and does not replace the environment approval.

The GitHub preflight found the required reviewer and v* scope, but administrator bypass was enabled. Both dedicated tag creation rules reported no bypass actors and the application change rule still included creation. The immutable-release and repository-variable reads returned 403. Git push dry run made no remote changes. See [owner checks](SDK-QUALIFICATION.md#owner-checks-now). Keep both publication variables unset until the relevant approvals and release steps.

After final review only, use the [draft procedure](SDK-QUALIFICATION.md#only-after-qualification-review-and-separate-upload-authorization) with revision **r2** throughout. The intended tag is `sdk-mpv-5338090df-msvc-r2`. The future URL is `https://github.com/DDRMin/MinFrame/releases/download/sdk-mpv-5338090df-msvc-r2/libmpv.zip`. The development application still rejects this URL by design. Never publish the private archives or use the withdrawn r1 URL.

## Private candidate evidence

The fresh SDK build in native/sdk-r2/private passed the option, AMD64 PE32+, import, export and x64 client link checks. Compared with r1, only two FFmpeg component configuration values changed and seven object build rules were removed. The final map lost exactly the four filter/helper object labels and gained none. Rechecked 3,396 listed FFmpeg input file hashes against the extracted tree. 2,318 were direct map source candidates. The r2 map index includes 3,649 object labels overall. The LLD inventory contains 291 entries. The private source ZIP has 161 entries and passed integrity and input hash checks. The known checkout and profile path patterns were absent from packaged evidence. Keep the raw logs private.

Replaying the private link with a modified zlib object produced a distinct marker-bearing AMD64 DLL, SHA-256 df19d7145a74393beb07e30b8da3e92bdcc33bbfca42996b2746c08630176c34. This checks the local relink route. The r1 source-only rebuild is historical evidence. No independent r2 source-only rebuild or playback of this modified r2 DLL is claimed.

| Local file | SHA-256 |
| --- | --- |
| r2 libmpv-2.dll | `bc2bd6489ac7fdaa8dbea2313cdecee743cf2df1f05598ae678d3abcc5a649d1` |
| r2 libmpv.zip | `771c83ba3df04aa98a2780481202bfdc7c802292ec238501c92c9014e2aea443` |
| Private r2 libmpv-source.zip | `ee11e6551e0f221507182fadb345cf6daffa0f6b5d2161a7ac078fc8ca83b926` |
| Trial 0.1.1-dev setup | `9cf287fd352736bf831abfa539053142a4dd329627ef714db1892b043d2ecda3` |
| Trial 0.1.1-dev portable | `83a3ef5eb3b8bb0e14b367128bd9761dbb93b76d3a4e95baf0381363bd84ac9d` |

The isolated checkout native/app-r2 contains a private development package in target/dist built with the r2 hashes, status blocked and the r2 notice material. Both checksum lists matched. All 88 candidate license entries matched the SDK source, application source and portable notices. The trial audit and DLL matched the SDK. WinGet preview validation passed. The workspace build passed formatting, locked check, Clippy with warnings denied, 68 Rust tests and both build modes with architecture checks. One interactive accessibility test remained ignored for r2. The 28 Python tests, 39-crate license audit, reference verification, actionlint and offline approval simulation passed.

The owner reported only Build Tools or uncertainty about the license. The Build Tools exception for building third-party open-source dependencies does not establish the licensing basis for this first-party app. Confirm a valid application build environment and qualify fresh release outputs there. Microsoft describes [Community eligibility for individual developers and open-source contributors](https://visualstudio.microsoft.com/vs/community/). No paid infrastructure or new IDE was installed.

The guarded silent per-user installation and actual 0.1.0-dev upgrade tests passed, including repair, uninstall and a separate clean check. No remaining registration or shortcuts were detected. No interactive installer retest on r2. The reference executable with the verified r2 DLL completed the same nine local media hashes under isolated settings. D3D11VA selected for all hardware inputs, software fallback worked, WASAPI was present and confirmed seeks reached EOF in Balanced, Performance and Battery Saver. One renderer drop on the short HEVC60 clip and none on the 96-second 4K60 clip (5,745 player presents). Zero decoder drops throughout. The temporary approval was removed. Local results remain under target/sdk-r2-e92if8ta. Packaging and installation overlapped this run. Treat it as a regression check only. No new paired performance comparison or visible-cadence claim.

The release commands refused SDK staging and release-mode packaging. No public tag, draft, upload, WinGet submission, push or repository setting change was made.
