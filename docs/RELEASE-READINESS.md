# MinFrame Windows release readiness · 2026-12-31

**Historical reference.** Use the [2027-01-01 owner checks](SDK-QUALIFICATION.md#owner-checks-now) for the current repository findings and replacement SDK. Do not follow the old SDK upload or variable examples below. The historical archive remains a private fallback.

**Distribution is blocked.** The current version is `0.1.1-dev`. The proposed `v0.1.1-beta.1` has no tag or release. Keep the SDK and packages private, including when sharing with friends. No approval has been granted for a native mirror or application release.

## What changed

- [Native audit](NATIVE-AUDIT.md), [dependency record](DEPENDENCIES.md), [SDK inventory](../packaging/windows/sdk-audit.json), `scripts/audit_native.py` and `LICENSES/native/candidate/` record new source, build and license evidence. The audit status remains `blocked`. Neither approval JSON file exists.
- `README.md`, `THIRD_PARTY_NOTICES.md` and `packaging/windows/NOTICE.txt` clarify original code rights and component terms. The existing Licenses button embeds that notice. The player, installer visuals, SDK pins, loader and playback code are unchanged.
- `scripts/release_guard.py`, `scripts/stage_sdk_release.py`, `scripts/package_windows.py`, `scripts/test_distribution.py`, `scripts/test-offline.ps1` and `scripts/test_release.py` now check native payload hashes, source availability, CI approval and the complete release file set. The private staging command checks both the original and copied SDK pair. The [guide](RELEASE.md) and [status](STATUS.md) describe qualification.
- `.github/workflows/windows-x64.yml` labels incomplete CI coverage. `.github/workflows/release-windows.yml` adds manual validation, rejects unprotected application tags in the build step, checks mandatory step outcomes, validates prerelease preview manifests and checks all six draft assets twice. Only tag pushes can upload or create drafts. Only draft and publication jobs request contents write. Publication also uses Actions read to [verify a deployment approval](https://docs.github.com/en/rest/actions/workflow-runs#get-the-review-history-for-a-workflow-run) for DDRMin and `windows-release`. Both use the built-in token. No personal token is needed by Actions.

## Evidence and remaining work

[GPL-3.0-or-later](../LICENSE) covers original application code in all four Cargo packages. The [CC0 dedication](../ARTWORK.md) is limited to original art where rights are held. The supplied PNG and three ICO hashes match [the asset inventory](ASSETS.md). System fonts and glyphs are referenced, with no font files or icon pack bundled. Benchmark images are excluded. [Rust inventory](../LICENSES/rust/inventory.json) covers 6 direct, 32 transitive and 1 lock-only dependency. All 39 offer MIT, with additional Unicode-3.0 terms for unicode-ident. Preserve all notices. The AMD64 NSIS 3.13.7507.353 tool archive and selected members matched their pins. The Unicode stub uses zlib, with no plug-ins shipped. Review MSVC runtime redistribution separately.

Both `target/audit/libmpv.zip` and `native/sdk-mpv-5338090df/libmpv.zip` match all 11 entries and [upstream artifact 17981817700](https://api.github.com/repos/mpv-player/mpv/actions/artifacts/17981817700). Keep an additional off-disk backup. SHA-256 values are below.

| Input | Digest |
| --- | --- |
| Archive | `a59064a3426502267a8da1e02f70b9f1b87fd57497a18de928dd367e9edd4194` |
| libmpv-2.dll | `e09a64bea72838a051e621794e38b049434094981396a6b305a8b745634f2c33` |

The mpv and FFmpeg commits, flags, job IDs, image chain and licenses are in [the audit](NATIVE-AUDIT.md). The direct import check found 52 allowed system or API-set names. See the local inventory under `target/qualification-20261231/dist/` for exact names. This does not cover runtime driver loads. Both FFmpeg image logs match the amd64 manifest. Both Java archives match the prefix. All 73 original candidate snapshots, 24 supplementary Git archives, 493 LAME r7175 files, 255 subrandr registry archives, nine reported checkouts and three pinned downloads are preserved privately. `native/sdk-mpv-5338090df/evidence/` holds the raw logs named by job ID with a `.txt` extension. See `sources/`, `candidates/`, `subrandr/` and `recovery/` beside it. `PARTIAL-sources.zip` passed archive integrity checks and contains 612 entries, including both recipe trees. Keep this incomplete kit and raw logs private.

**Still needed from the upstream builder or an independently verified rebuild** — retained objects and static libraries, applied patches and exact cached input graph, recursive submodules, generated sources, compiler runtimes, selected license options, ISA baseline and reproducible JAR evidence. Request the final link map, full build command lines and immutable source bundle for job 161172173701. Review codec patent terms, including LCEVC and AMF, separately. Neither availability of Git sources nor the LGPL build flags settle these questions. [FFmpeg guidance](https://ffmpeg.org/legal.html), [GPLv3 §6](https://opensource.org/license/gpl-3-0) and [LGPLv3 §4](https://opensource.org/license/lgpl-3-0) inform the review.

The existing [user replacement path](LIBRARY-REPLACEMENT.md) supports a compatible, individually authorized adjacent DLL by canonical path and SHA-256, or an application rebuild. CI and staging retain strict pins. Test actual user modification and relinking both at this boundary and inside the static library graph. If upstream cannot provide the evidence, evaluate [the MSVC rebuild proposal](NATIVE-AUDIT.md#evidence-still-required) under `sdk-mpv-5338090df-msvc-r1`. Do not reuse the current pins or publish the proposed replacement without renewed qualification.

## Checks actually run

| Environment | Outcome |
| --- | --- |
| Local Windows x64 | `scripts/build.ps1` passed formatting, workspace checks, Clippy with warnings denied, 68 tests and both debug and optimized AMD64 builds. One interactive accessibility test was ignored. Existing build cache used. |
| Local audit | `scripts/verify-engine.py`, `scripts/license_audit.py`, 16 Python tests, actionlint 1.7.12 and PowerShell syntax checks passed. SDK staging refused the blocked review and created no release directory. A simulated manual dispatch rejected the proposed tag against the development version and rejected a dirty checkout. |
| Local packaging | Private development build under `target/qualification-20261231/dist/`. Setup, portable ZIP, application source, inventory and checksums verified. Compared license documents and engine hash across packages. The three preview manifests under `target/qualification-20261231/winget-preview/` passed the installed WinGet validator. No installation, release source kit or submission. These results apply to the development snapshot, including uncommitted release work. |
| Offline workflow simulation | Executed the PowerShell draft and publication steps with a simulated GitHub CLI and six fixture files. Correct approval and assets passed. Wrong reviewer and changed digests failed. No network write. |
| [GitHub Windows x64 run 52828298463](https://github.com/DDRMin/MinFrame/actions/runs/52828298463) | Succeeded on `94f026a` before these local changes. Package, silent setup and WinGet steps skipped because CI saw no mirror URL. No hosted release rehearsal or publication has run for this work. |

After mirror authorization, run the [full matrix](RELEASE.md#test-matrix) on an exact clean revision. A fresh GitHub Windows x64 runner covers the build, automated analysis, packaging, silent per-user setup, paths, shortcuts, repair, cleanup and manifest validation. Use an isolated Windows 11 VM for actual older-version upgrades, all-users installation, UAC, offline tests, interrupted transactions and WinGet installation. Use a physical PC with a disposable profile for the interactive tests, running-player cancellation and resume, portable playback, accessibility, D3D11VA, SDR/HDR, audio, timing, memory and power measurements. None of those installations or live playback tests were run here. Do not infer hardware results from CI.

## GitHub owner checklist

Read-only findings for `DDRMin/MinFrame`. No settings were changed.

1. [Environment settings](https://github.com/DDRMin/MinFrame/settings/environments) → `windows-release`. Verified DDRMin is the only required reviewer, **Prevent self-review** is off and the only deployment pattern is a tag matching `v*`. **Allow administrators to bypass configured protection rules** is currently on. Deselect it and save. [GitHub environment guide](https://docs.github.com/en/actions/how-tos/deploy/configure-and-manage-deployments/manage-environments).
2. In [Rulesets](https://github.com/DDRMin/MinFrame/settings/rules), first confirm **Restrict release tag creation** (30923371) is active, targets `v*` and allows only Repository admin to bypass creation. Then in **Protect release tags** (30872559), clear **Restrict creations** and remove its admin bypass together. Keep updates, deletions and force pushes blocked with no bypass. That ruleset currently allows administrators to change or delete existing versions. Keep the two creation rules active. Both currently report repository role ID 5 with always bypass. Confirm the displayed role is Repository admin. SDK rules 30923290 and 30923325 already separate creation and change protection for `sdk-*`, with no change-rule bypass. Main currently reports unprotected. Protect reviewed changes to main, particularly workflows and approval files.
3. **Unverified, HTTP 403** — Settings → General → Releases → **Enable release immutability**. Check before any release. [GitHub instructions](https://docs.github.com/en/code-security/how-tos/secure-your-supply-chain/establish-provenance-and-integrity/prevent-release-changes).
4. **Unverified, HTTP 403** — Settings → Secrets and variables → Actions → Variables → Repository variables. Keep `MINFRAME_SDK_URL` absent until the approved mirror is available. Keep `MINFRAME_PUBLICATION_TAG` absent except for a specifically authorized release. Check Settings → Actions → General → Workflow permissions for read-only defaults and permitted job-specific writes. No broader access was requested.

## SDK staging

No files are ready to upload today. After the native review, put the complete `libmpv-source.zip` next to the preserved SDK under `native/sdk-mpv-5338090df/`. Include top-level `BUILD.md`, `RELINK.md`, `NOTICES.md` and `SOURCES.json`. Include the actual archives under `sources/`, scripts, configuration and applicable patches under `build/`, full texts under `licenses/`, and any required object files and installation information. In `SOURCES.json`, set `sdk_sha256` to the exact binary archive digest and `files` to an object mapping every payload path except those four documents to its lowercase SHA-256. Record repository, revision, configuration, license selection and source-to-binary mapping as additional provenance. Keep paths unique and relative.

After an independent review follow [the approval procedure](RELEASE.md#repository-setup-and-first-official-release) for `packaging/windows/sdk-review.md`, `sdk-audit.json` and `sdk-approval.json`. Only then run `python scripts/stage_sdk_release.py`. The exact future directory, relative to the checkout root, is `native/sdk-mpv-5338090df/release/`. Its eight assets are `libmpv.zip`, `libmpv-source.zip`, `BUILD.md`, `RELINK.md`, `NOTICES.md`, `SOURCES.json`, `sdk-audit.json` and `SHA256SUMS.txt`. The checksum file covers the other seven. With separate explicit upload permission create a draft on the reviewed commit, inspect every asset before publication and do not mark this SDK as the latest app release.

### SDK release description for use after approval

> **MinFrame native SDK · Windows x64 · mpv 5338090df**
>
> This dependency snapshot is for building MinFrame. For the player, choose a MinFrame application release.
>
> `libmpv.zip` contains the upstream Windows x64 SDK from mpv build 52123054167, with FFmpeg a37b4b5101bc0900e54d1d017bc31b345572cec7. Its SHA-256 is `a59064a3426502267a8da1e02f70b9f1b87fd57497a18de928dd367e9edd4194`. Verify the downloads with `SHA256SUMS.txt` before use.
>
> Download `libmpv-source.zip` here for the matching sources, build inputs, license texts and relinking materials. See `BUILD.md` for rebuilding, `RELINK.md` for modification and replacement, `NOTICES.md` for third-party rights, and `SOURCES.json` and `sdk-audit.json` for provenance. Preserve applicable notices and provide corresponding source when redistributing under the respective licenses.

Only after verifying the published SDK tag `sdk-mpv-5338090df`, set the repository variable to the following URL.

```powershell
gh variable set MINFRAME_SDK_URL --repo DDRMin/MinFrame --body 'https://github.com/DDRMin/MinFrame/releases/download/sdk-mpv-5338090df/libmpv.zip'
```

## Application prerelease

These are future owner actions. Stop on any failure. Do not run the tag or publication steps until the native audit, configuration and tests pass and the specific release is authorized.

**Push the reviewed preparation commit only**, with workflow-writing access, from the project root. If main requires a PR, push the preparation branch described in the [guide](RELEASE.md#repository-setup-and-first-official-release) instead and merge it after review.

```powershell
git fetch origin main
git status --short --branch
git log --oneline origin/main..HEAD
git diff --stat origin/main...HEAD
git push origin HEAD:refs/heads/main
```

**Prepare the candidate** on clean, current main after the SDK mirror and rights are resolved. These PowerShell 7 commands change the workspace version and refresh local package entries without updating registry dependencies. Inspect the diff and stop if unrelated inputs change.

```powershell
python -c 'from pathlib import Path; p=Path("Cargo.toml"); b=p.read_bytes(); assert b.count(b"0.1.1-dev")==1; p.write_bytes(b.replace(b"0.1.1-dev",b"0.1.1-beta.1"))'
cargo check --workspace --offline --target x86_64-pc-windows-msvc
git diff -- Cargo.toml Cargo.lock
python scripts/license_audit.py
```

Update the version in the README and status. Finalize the installer notice and all native terms. The notice must link to `https://github.com/DDRMin/MinFrame/releases/tag/v0.1.1-beta.1` and identify `MinFrame-0.1.1-beta.1-windows-x64-source.zip` and `libmpv-source.zip`. Commit the candidate only after review, then qualify a clean checkout with the [test matrix](RELEASE.md#test-matrix). Use the actual previous reviewed installer for the upgrade case. Record revision, logs, test machines, licenses, corresponding source and relinking results in `packaging/windows/review.md`. Only after DDRMin accepts all requirements add the version-specific `packaging/windows/approval.json` using [the exact bindings](../scripts/release_guard.py). A changed lockfile, license tree, artwork or other bound input needs fresh review.

```powershell
git add Cargo.toml Cargo.lock README.md docs/STATUS.md packaging/windows/NOTICE.txt THIRD_PARTY_NOTICES.md
git commit -m "Prepare MinFrame 0.1.1-beta.1 candidate"
# After qualification and explicit approval only
git add packaging/windows/review.md packaging/windows/approval.json
git commit -m "Record reviewed Windows qualification for 0.1.1-beta.1"
git push origin HEAD:refs/heads/main
```

**Rehearse before tagging** on the exact approved commit. Use Actions → Windows release → Run workflow → main → proposed_tag `v0.1.1-beta.1`, or the following commands. Choose the newly created run with the same HEAD SHA. Check all mandatory steps, including installer tests and WinGet preview. Draft, upload and publish must be skipped for dispatch.

```powershell
$tag = 'v0.1.1-beta.1'
gh workflow run release-windows.yml --repo DDRMin/MinFrame --ref main -f proposed_tag=$tag
gh run list --repo DDRMin/MinFrame --workflow release-windows.yml --event workflow_dispatch --limit 5
$run = Read-Host 'New dry-run ID'
gh run watch $run --repo DDRMin/MinFrame --exit-status
if ($LASTEXITCODE) { throw 'Dry run failed' }
$check = gh run view $run --repo DDRMin/MinFrame --json headSha,event,conclusion,url | ConvertFrom-Json
if ($check.event -ne 'workflow_dispatch' -or $check.conclusion -ne 'success' -or $check.headSha -cne (git rev-parse HEAD)) { throw 'Wrong dry run' }
```

**Only with explicit application release permission** on the same clean revision, arm the deployment review and create the single protected tag. If the tag exists or a push fails, stop and clear the publication variable. Never move or replace an existing tag.

```powershell
git fetch origin main
if ($LASTEXITCODE -or (git status --porcelain) -or (git rev-parse HEAD) -cne $check.headSha -or (git rev-parse origin/main) -cne $check.headSha) { throw 'Revalidate main' }
git tag -a $tag -m 'MinFrame 0.1.1-beta.1' $check.headSha
if ($LASTEXITCODE) { throw 'Tag creation failed' }
gh variable set MINFRAME_PUBLICATION_TAG --repo DDRMin/MinFrame --body $tag
if ($LASTEXITCODE) { throw 'Publication review could not be scheduled' }
git push origin "refs/tags/$tag"
if ($LASTEXITCODE) { gh variable delete MINFRAME_PUBLICATION_TAG --repo DDRMin/MinFrame; throw 'Push failed' }
gh run list --repo DDRMin/MinFrame --workflow release-windows.yml --event push --limit 5
```

Open the matching run. Inspect the draft, generated notes, prerelease flag and six uploaded assets. Compare their digests and inspect both source archives. Reject any discrepancy. Use **Review deployments → windows-release → Approve and deploy** as DDRMin when ready. Avoid publishing directly from the draft UI. Clear the variable after the run, including after rejection. If the publication job is skipped, do not bypass it.

```powershell
$releaseRun = Read-Host 'Tag workflow run ID'
gh run watch $releaseRun --repo DDRMin/MinFrame --exit-status
$failed = $LASTEXITCODE
gh variable delete MINFRAME_PUBLICATION_TAG --repo DDRMin/MinFrame
if ($failed -or $LASTEXITCODE) { throw 'Check release result and variable cleanup' }
$release = gh api "repos/DDRMin/MinFrame/releases/tags/$tag" | ConvertFrom-Json
if ($LASTEXITCODE -or !$release -or $release.draft -or !$release.prerelease -or !$release.immutable -or $release.assets.Count -ne 6) { throw 'Unexpected release state' }
$out = Join-Path $env:TEMP ("MinFrame-verify-" + [guid]::NewGuid())
gh release download $tag --repo DDRMin/MinFrame --dir $out
if ($LASTEXITCODE) { throw 'Download failed' }
$base = "MinFrame-$($tag.Substring(1))-windows-x64"
$names = @("$base-setup.exe","$base-portable.zip","$base-source.zip","libmpv-source.zip","inventory.json")
$sums = Get-Content -LiteralPath "$out/SHA256SUMS.txt"
if ($sums.Count -ne 5) { throw 'Unexpected checksum count' }
foreach ($name in ($names + 'SHA256SUMS.txt')) {
    $hash = (Get-FileHash -LiteralPath "$out/$name" -Algorithm SHA256 -ErrorAction Stop).Hash.ToLowerInvariant()
    $asset = @($release.assets | Where-Object { $_.name -ceq $name })
    if ($asset.Count -ne 1 -or $asset[0].digest -cne "sha256:$hash") { throw "GitHub digest mismatch $name" }
    if ($name -ne 'SHA256SUMS.txt' -and $sums -cnotcontains "$hash  $name") { throw "Checksum mismatch $name" }
}
```

**WinGet is for a later stable release.** Do not submit this beta. For example, after a separately reviewed and published `v0.1.1`, run `gh workflow run winget.yml --repo DDRMin/MinFrame --ref v0.1.1`. Open Actions → Prepare WinGet update, download `winget-v0.1.1` from that run and extract it. Verify publisher availability with `winget search --id DDRMin.MinFrame --exact`. In a new branch of your fork of [microsoft/winget-pkgs](https://github.com/microsoft/winget-pkgs), copy the three YAML files into `manifests/d/DDRMin/MinFrame/0.1.1/`, run `winget validate --manifest manifests/d/DDRMin/MinFrame/0.1.1` and complete the disposable VM checks. Only with explicit submission approval, commit that directory, push the branch to your fork and open a pull request against the upstream default branch. Check catalog acceptance separately.
