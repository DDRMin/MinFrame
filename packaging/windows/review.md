# MinFrame 0.1.1-beta.1 for Windows x64

DDRMin authorized publication with the tested [SDK r2](sdk-review.md). The first-party code is GPL-3.0-or-later. ARTWORK.md records CC0 terms for the listed graphics. THIRD_PARTY_NOTICES.md describes the Rust and native inputs and the plugin-free NSIS Unicode zlib stub. The license audit verified the 39 locked crates. Application sources include the crate archives and installer scripts. Supply both source ZIPs with the downloads. Users may rebuild and replace the library as described in LIBRARY-REPLACEMENT.md. Keep the explicit path and hash checks.

The [existing r2 trials](../../docs/SDK-R2.md) covered nine media inputs, hardware and software decode, audio output, local silent install, repair, upgrade from 0.1.0-dev and removal. These were development builds with this exact DLL. The versioned application must pass the hosted Windows x64 build, package and installation checks before publication. Use the existing Windows runner with Visual Studio for final application builds. No additional local Visual Studio entitlement is assumed.

Physical HDR and clean Windows VM qualification were skipped for this beta. Neither is a verified capability. WinGet submission is deferred.
