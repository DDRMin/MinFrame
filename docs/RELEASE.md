# MinFrame Windows release guide

The [r2 preflight](SDK-R2.md) supersedes the proposed r1 SDK release. The approved scope of the HDR and VM skips is limited to the first beta with the exact reviewed r2 DLL. Preserve all other review and publication controls.

For the replacement SDK use the [private trial and owner procedure](SDK-QUALIFICATION.md). The original URL and backup references in this guide describe the existing application pins only. Neither SDK is authorized for publication.

**Keep current binaries local.** See the [current findings and owner checklist](RELEASE-READINESS.md). Original code is [GPL-3.0-or-later](../LICENSE). No public release, WinGet submission or redistribution approval exists. See [review requirements](DEPENDENCIES.md), [architecture](decisions/006-windows-packaging.md) and the [qualification record](STATUS.md). Build Windows 11 x64 on native AMD64 with the MSVC target.

## Build both packages

Use PowerShell 7, Git, Python 3.11 or newer, stable Rust with rustfmt and Clippy, MSVC x64 tools, Windows SDK x64 and 7-Zip x64 in its standard Program Files location. The workflows request Rust 1.101.0 with rust-docs, Clippy and rustfmt. Run `cargo fetch --locked` once to cache the complete source graph. Verify it offline with `python scripts/license_audit.py`. Keep baseline CPU flags and static CRT in `.cargo/config.toml`. Environment overrides such as `RUSTFLAGS` can defeat them. The package audit rejects unexpected imports. A release build needs a trusted workspace and trusted tools.

1. Preserve `target/audit/libmpv.zip`. The original rolling upstream URL returned HTTP 404 on 2026-12-30. Packaging can also read the exact backup from `native/sdk-mpv-5338090df/libmpv.zip`. Downloads require the specific GitHub mirror below. Keep the original hash. Never put signed URLs, tokens or private data in repository variables. Do not expose an unapproved SDK to pull requests or the public.
2. Run the commands below. `-Fetch` obtains missing inputs only. The AMD64 [NSIS fork](https://github.com/negrutiu/nsis/releases/tag/v3.13.7507.353) archive is verified before selective extraction. Its installer is never run. With both ZIP and `target/nsis-amd64.exe` cached and Cargo dependencies available, omit `-Fetch`. Avoid `cargo clean`.
3. Use **only** `target/dist` for validation. Cargo's standalone setup build has no payload until packaging supplies one. `-SkipBuild` reuses a previously verified player. A fresh output directory prevents confusion with previous versions. Do not distribute or reuse partial output after any failure.

```powershell
./scripts/environment.ps1
./scripts/package.ps1 -Fetch
python -m unittest discover -s scripts -p "test_*.py"
python scripts/winget.py --preview
```

The player version, Windows resources, NSIS metadata, filenames, installed version and manifests derive from Cargo. Numeric resources use major.minor.patch.0. Text preserves the prerelease suffix. Packaging emits `MinFrame-<version>-windows-x64-setup.exe`, `MinFrame-<version>-windows-x64-portable.zip`, the matching `-source.zip`, `inventory.json` and `SHA256SUMS.txt`. The application source ZIP includes the original graphics, build scripts and locked crates. Release mode also requires and includes the reviewed `libmpv-source.zip`. Development output lacks that archive. The JSON lists Cargo licenses, source references, immediate imports and hashes for both hosts, workers, player and engine DLL. This inventory is not a full transitive SBOM or a provenance attestation.

Verify against checksums obtained from a trusted release. Hashes supplied alongside an untrusted file cannot authenticate its publisher.

```powershell
Get-Content ./target/dist/SHA256SUMS.txt | ForEach-Object {
    if ($_ -cnotmatch '^([a-f0-9]{64})  ([A-Za-z0-9.-]+)$') { throw 'Malformed checksum' }
    $file = Join-Path ./target/dist $Matches[2]
    if ((Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash -ne $Matches[1]) { throw "Mismatch $file" }
}
```

## Setup, repair and removal

The player and both setup hosts are native Windows GUI executables. The desktop test checks the common DPI icon resources and captures the install, options, progress, completion, removal and removed screens. The redesigned setup window uses native controls, Windows text shaping and antialiased drawing. Its software drawing surface is owned by the window and released before process shutdown. No setup rendering runs in the player.

Run setup as the intended standard user. On first installation, choose **Just me** or **All users**. All users requests Windows approval for a separate worker and uses the fixed x64 Program Files folder. Its shortcuts and registrations are shared. Each account keeps its own settings. Updates retain the registered scope. To switch scopes, uninstall and install again.

The default **Just me** option uses `%LOCALAPPDATA%\Programs\MinFrame`. Enter an unused folder on a trusted local fixed drive. Use a short absolute drive path, at most 190 UTF-16 units. Mapped drives, links, junctions, reserved names, parent traversal, drive roots, % and invalid Windows characters are refused. Never install into a shared writable tree. Use the portable ZIP for removable storage.

The Start menu shortcut is optional and selected by default. Desktop, media registration and Explorer verbs are opt-in. Select defaults in Windows Settings → Apps → Default apps. Registration leaves UserChoice untouched. Rerunning setup repairs or updates in place and keeps the previous options unless changed. Uninstall before moving to another folder. Use Installed apps or `Uninstall.exe`. All ordinary removal preserves `%LOCALAPPDATA%\MinFrame` including shortcuts, appearance, presets and placement. There is no history database or automatic data purge.

An older registered copy offers **Update**. With no open player, setup confirms the installed and proposed versions. The same version offers **Repair**. **Back** returns to the options without starting work. Setup leaves newer or unrecognized versions alone. Use a matching or more recent installer, or remove a damaged registration through Installed apps first.

When the installed player is open, clicking **Update** or **Repair** immediately asks for permission before staging files. **Cancel** leaves playback running. **Save and close** asks each matching player to pause and record its current local file, position and pause state in a temporary memory mapping. Setup closes those players normally and reopens the media in the original account after completion. A legacy build that cannot provide a position shows a warning instead. Uninstall only asks to close. A later file lock offers **Try again** without closing additional instances. Other accounts may need to close MinFrame independently. See [ADR 008](decisions/008-maintenance.md).

For scripting, wait for these GUI executables. The example uses a new log and installation folder. Use your actual version. The final argument follows [NSIS command-line conventions](https://nsis.sourceforge.io/Docs/Chapter3.html) with a case-sensitive `/S` and an unquoted, final `/D=` even with spaces. The host also accepts a single quoted path argument. No UAC prompt is required for a writable per-user directory.

```powershell
$setup = (Resolve-Path ./target/dist/MinFrame-0.1.1-dev-windows-x64-setup.exe).Path
$dest = Join-Path $env:LOCALAPPDATA 'Programs\MinFrame'
$log = Join-Path $env:TEMP "MinFrame-test-$([guid]::NewGuid()).log"
$p = Start-Process $setup -ArgumentList "/S /LOG=$log /D=$dest" -Wait -PassThru -WindowStyle Hidden
if ($p.ExitCode) { throw "Setup failed $($p.ExitCode)" }
# Upgrade or repair. Omit /CLOSE to abort on an open player.
Start-Process $setup -ArgumentList '/S /CLOSE' -Wait -PassThru -WindowStyle Hidden
# Run when removal is intended.
Start-Process "$dest\Uninstall.exe" -ArgumentList '/S' -Wait -PassThru -WindowStyle Hidden
```

`/ALLUSERS` selects machine setup without a custom `/D=`. `/STARTMENU` and `/NOSTARTMENU` set the Start shortcut. `/S /PROGRESS` displays progress and exits without a Finish prompt. `/DESKTOP`, `/REGISTER` and `/CONTEXT` enable the optional integrations. `/CLOSE` authorizes closing matching installed windows with a shared 15-second timeout. Silent installation never reopens a player. Setup never forces termination. Silent modes skip confirmation and return 32 for an open player without /CLOSE or for a remaining lock. `/LOG=` must specify a new file under an existing directory. Default logs are `%TEMP%\MinFrame-<pid>-<id>.log` and contain local paths. Preflight failures before log creation only return an exit code in silent mode.

| Exit | Meaning and action |
| --- | --- |
| 0 | The operation completed. Allow up to 10 seconds for final removal of the running uninstaller. |
| 32 | A file or player is busy. Close the installed player, then retry. |
| 87 | Invalid arguments, installation record or target. Inspect the folder and previous transaction. |
| 1602 | User cancelled before commit. Extraction can finish before cancellation is observed. |
| 1603 | Setup or I/O failure. Check the log, permissions, free space and input integrity. |
| 1618 | Another setup instance in this session is active. |
| 1638 | The installed version is newer or cannot be verified. No files were replaced. |

Keep several hundred MiB free for staging and the previous version. Never put other files inside the installation directory. The uninstaller refuses unknown entries. If interrupted, stop running setup, preserve both sibling folders ending in `.MinFrame-new` and `.MinFrame-previous`, and inspect the log and hashes. Rerunning setup restores a marked previous directory when the registered directory is absent. If an extra sibling still exists, move it intact to a trusted backup location after verifying ownership and retry. A hard stop during registry changes may require manual repair. Logs and a small final cleanup engine can remain in Windows Temp. A locked machine cleanup engine under Program Files is scheduled for deletion at the next reboot. They do not run at startup.

For portable use extract everything together and retain `MinFrame.portable`. Copy `Data` when moving between releases. A failed write probe stops startup. User-initiated exports go where selected. Windows itself can retain normal shell or driver caches.

## Test matrix

- **Disposable CI profile**. `python scripts/test_distribution.py` checks hashes, architecture, shared binary identity, Unicode paths, both shortcuts, optional registration, invalid destinations, refusal of extra files, interrupted rename recovery, silent repair, uninstall and clean reinstall without options. It changes real user registration temporarily. Use a clean account. It refuses detected conflicts. The Python unit suite includes release guard, manifest and playback analysis tests.
- **Interactive Windows desktop**. `python scripts/test_distribution.py --desktop target/media/avc.mkv` needs the local synthetic AVC/AAC fixture, FFmpeg and a usable audio and graphics device. It exercises cancellation, concurrency, silent progress, targeted close and refusal during repair and removal, locked-file retry, settings isolation, corrupt or absent DLLs and playback. It temporarily changes the disposable DisplayVersion to test downgrade and damaged-record handling. Using both --desktop and --previous adds interactive update cancellation and completion. Client captures under `target/installer-*.png` may show local paths. Review before sharing. Also run `./scripts/smoke.ps1` and `cargo test --locked -p minframe --test accessibility -- --ignored`. For an actual older compatible installer repeat with `--previous <verified-old-setup.exe>`. Do not execute arbitrary downloads.
- **Clean Windows 11 x64 VM**. Take a standard-user snapshot with no developer tools, separately copy the complete distribution including both source ZIPs and checksums, an AVC/AAC clip and `scripts/test-offline.ps1`, disconnect networking and run `.\test-offline.ps1 -Distribution .\dist -Clip .\video.mp4` from native Windows PowerShell. Check installed and portable launches manually including audio, Open with, Explorer, preserved defaults, kiosk permissions and unplugged removable storage. Repeat a forced interruption in the VM during both extraction and registration. Inspect rollback and retained files. Revert the snapshot.
- **WinGet VM**. Validate the exact stable manifests first. In a disposable VM already configured for trusted local manifests, run `winget install --manifest <version-folder> --silent` with a published, reachable installer. Install a previous real version and run `winget upgrade --manifest <new-version-folder> --silent`. Check `winget list --id DDRMin.MinFrame --exact`, registry version, settings and `winget uninstall --id DDRMin.MinFrame --exact --silent`. A generated YAML file alone cannot test installation.
- **Hardware**. Check keyboard, Narrator, high contrast, light and dark, transparency off, motion off, monitor transitions, scaling and real playback on both CPU vendors. Follow [display qualification](DISPLAY-QUALIFICATION.md) before image-quality or power claims.

## Repository setup and first official release

No SDK or app is currently cleared for distribution. GitHub configuration is an owner action. The local implementation does not configure settings. Use an account with access to this repository and permission to write workflow files for a push. No PAT belongs in Actions. Review the local commits and push only the selected branch, without tags.

```powershell
git log --oneline origin/main..HEAD
git diff --stat origin/main...HEAD
git push origin HEAD:refs/heads/minframe-windows-release
```

1. Under Settings → Rules → Rulesets protect main with reviewed changes, including workflows, license files, audits and release scripts. Protect tags matching `v*` and separately `sdk-*`. Restrict creation to the authorized release maintainer. Block updates and deletions for everyone, including release automation. Separate the creation rule from the update and deletion rules so the creator cannot bypass the latter. Protect the default branch and allow only reviewed official actions pinned to full commit IDs. Use read-only default workflow permissions and allow explicit job permissions. Only draft and publish request contents write. Neither checks out or runs application code.
2. Enable [immutable releases](https://docs.github.com/en/code-security/concepts/supply-chain-security/immutable-releases) under repository settings. Precreate [windows-release](https://docs.github.com/en/actions/how-tos/deploy/configure-and-manage-deployments/manage-environments) under Environments. Select only deployment **tags** matching `v*`. Require DDRMin, allow self-review for the sole maintainer and disallow administrator bypass. Verify these rules before authorizing any tag. Referencing an absent environment can create one without protection. Leave `MINFRAME_PUBLICATION_TAG` unset if required approval is unavailable. No credentials are needed in this environment.
3. Resolve the [native blockers](NATIVE-AUDIT.md) first. A new reviewed build needs separate pins, tag and review. For this exact build only, place complete native source beside the backed-up ZIP under the name `libmpv-source.zip`. Use the [native source layout and staging instructions](RELEASE-READINESS.md#sdk-staging). Include BUILD.md, RELINK.md, NOTICES.md and SOURCES.json plus the actual sources, patches and relink materials. Document the independent review in `packaging/windows/sdk-review.md`. A reviewed change to the audit must replace the blocked status with approved, backed by the verified component inventory. Commit `sdk-approval.json` beside it only after review. The required fields and SHA-256 bindings are in [sdk_review](../scripts/release_guard.py). `notice_digest()` binds the license tree. The script does not grant permission. Never use PARTIAL-sources.zip.
4. After review, run `python scripts/stage_sdk_release.py`. Only after a passing check and separate authorization, make a GitHub draft on tag `sdk-mpv-5338090df` at the reviewed commit. Attach all eight files from the private release directory before publishing. Inspect every asset digest. SDK tags never trigger app releases. Once the approved assets are publicly accessible, set the repository variable under Settings → Secrets and variables → Actions → Variables, or run the following command.

```powershell
gh variable set MINFRAME_SDK_URL --repo DDRMin/MinFrame --body 'https://github.com/DDRMin/MinFrame/releases/download/sdk-mpv-5338090df/libmpv.zip'
```

5. Branch CI runs the Rust and Python checks without environment approval. When the mirror variable is empty, the summary warns that packaging, setup and WinGet checks are skipped. Release builds on fresh runners fail without the approved assets. Require a complete green run with packaging before tagging. Select the exact Cargo version, refresh Cargo.lock, qualify a clean checkout, replace the development notices with approved final terms, the exact release page URL and the two source ZIP filenames and record the evidence in `packaging/windows/review.md`. Only after DDRMin approves the exact inputs, supply `packaging/windows/approval.json` with the fields in `approve()`. The application and SDK review records are independent. Run `./scripts/package.ps1 -ReleaseGate` with an empty target/dist and the qualification matrix above. Check stable manifests with `python scripts/winget.py`. Do not tag the current development snapshot.
6. Before creating a tag, dispatch the [manual dry run](RELEASE-READINESS.md#application-prerelease) for the exact reviewed version on main. It performs the same build, package, setup and WinGet checks with read-only permissions. It never uploads files, creates a draft or requests environment approval. A missing WinGet client fails validation. Prereleases validate preview manifests only.

   A protected `v*` push requires the Cargo version and a main ancestor. It runs the build, tests, install validation and WinGet validation, then creates a new draft containing setup, portable, application source, native source, inventory and checksums. No existing assets are replaced. A prerelease suffix marks the draft as prerelease. By default the workflow stops at the draft. To schedule a publication review for an **approved future version**, set the exact repository variable **before** pushing its tag. The following is an example for an already reviewed and merged 0.1.1-beta.1 on clean main.

```powershell
gh variable set MINFRAME_PUBLICATION_TAG --repo DDRMin/MinFrame --body v0.1.1-beta.1
git tag -a v0.1.1-beta.1 -m "MinFrame 0.1.1-beta.1"
git push origin refs/tags/v0.1.1-beta.1
```

7. Review the complete draft and release notes. Compare all six downloads with the build, confirm the source is usable and approve the waiting `windows-release` job only when ready. The job checks the run’s deployment review history for the DDRMin account, the tag commit, release ID, draft status, prerelease flag and each GitHub asset digest before setting draft to false with the built-in token. Reject the job on any discrepancy. Clear `MINFRAME_PUBLICATION_TAG` after the run with `gh variable delete MINFRAME_PUBLICATION_TAG --repo DDRMin/MinFrame`. Changing the variable later does not arm a skipped job. Inspect partial or draft-only releases manually. Never move tags or bypass review.
8. A [GITHUB_TOKEN publication](https://docs.github.com/en/actions/concepts/security/github_token) normally does not trigger another release workflow. For a published stable tag explicitly run `gh workflow run winget.yml --repo DDRMin/MinFrame --ref v0.1.1` with the actual tag. The workflow also accepts a human-published stable event. It verifies the published state, tag, digest and manifest schema, then produces an artifact without submitting it. Confirm WinGet availability on the runner beforehand.
9. Recheck `winget search --id DDRMin.MinFrame --exact`, the publisher namespace and [community repository](https://github.com/microsoft/winget-pkgs) before first submission. Follow the [manifest guide](https://learn.microsoft.com/en-us/windows/package-manager/package/manifest). Fork that repository with your own account. Copy the generated `manifests/d/DDRMin/MinFrame/<version>` folder into a new branch. Run `winget validate --manifest <folder>` and the VM checks. Only with approval, open a PR and address automated review. Repeat for each stable release using the workflow artifact. Confirm acceptance in the catalog separately.

## Optional signing

Unsigned development builds may trigger SmartScreen. Do not bypass Windows protection. On a trusted signing machine provision a code-signing certificate in the current user's certificate store and set `MINFRAME_SIGN_SHA1` to the 40-hex certificate thumbprint. Run packaging with the SDK x64 SignTool and timestamp connectivity. The selector identifies the certificate. Signatures and RFC 3161 timestamps use SHA-256. The script signs the player once, both NSIS workers, maintenance host and setup before final hashes. Never re-sign libmpv. No certificate is required for local evaluation. Hosted jobs are unsigned by default. If enabling CI signing, use a protected signing runner or key service isolated from pull requests, with scoped environment credentials. Never commit or echo a private key.
