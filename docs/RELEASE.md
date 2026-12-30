# MinFrame Windows release guide

**Local evaluation only.** No public release, WinGet submission or redistribution approval exists. See [review requirements](DEPENDENCIES.md), [architecture](decisions/006-windows-packaging.md) and the [qualification record](STATUS.md). Build Windows 11 x64 on native AMD64 with the MSVC target.

## Build both packages

Use PowerShell 7, Git, Python 3.11 or newer, stable Rust with rustfmt and Clippy, MSVC x64 tools, Windows SDK x64 and 7-Zip x64 in its standard Program Files location. The workflows request Rust 1.101.0. Keep baseline CPU flags and static CRT in `.cargo/config.toml`. Environment overrides such as `RUSTFLAGS` can defeat them. The package audit rejects unexpected imports. A release build needs a trusted workspace and trusted tools.

1. Preserve `target/audit/libmpv.zip`. The original rolling upstream URL returned HTTP 404 on 2026-12-30. Restore an exact approved backup there, or set `MINFRAME_SDK_URL` to an authorized credential-free HTTPS location for the exact archive. Keep the original hash. Never put signed URLs, tokens or private data in repository variables. Do not expose an unapproved SDK to pull requests or the public.
2. Run the commands below. `-Fetch` obtains missing inputs only. The AMD64 [NSIS fork](https://github.com/negrutiu/nsis/releases/tag/v3.13.7507.353) archive is verified before selective extraction. Its installer is never run. With both ZIP and `target/nsis-amd64.exe` cached and Cargo dependencies available, omit `-Fetch`. Avoid `cargo clean`.
3. Use **only** `target/dist` for validation. Cargo's standalone setup build has no payload until packaging supplies one. `-SkipBuild` reuses a previously verified player. A fresh output directory prevents confusion with previous versions. Do not distribute or reuse partial output after any failure.

```powershell
./scripts/environment.ps1
./scripts/package.ps1 -Fetch
python -m unittest discover -s scripts -p "test_*.py"
python scripts/winget.py --preview
```

The player version, Windows resources, NSIS metadata, filenames, installed version and manifests derive from Cargo. Numeric resources use major.minor.patch.0. Text preserves the prerelease suffix. Packaging emits `MinFrame-<version>-windows-x64-setup.exe`, `MinFrame-<version>-windows-x64-portable.zip`, `inventory.json` and `SHA256SUMS.txt`. The JSON lists Cargo licenses, source references, immediate imports and hashes for both hosts, workers, player and engine DLL. This inventory is not a full transitive SBOM or a provenance attestation.

Verify against checksums obtained from a trusted release. Hashes supplied alongside an untrusted file cannot authenticate its publisher.

```powershell
Get-Content ./target/dist/SHA256SUMS.txt | ForEach-Object {
    if ($_ -cnotmatch '^([a-f0-9]{64})  ([A-Za-z0-9.-]+)$') { throw 'Malformed checksum' }
    $file = Join-Path ./target/dist $Matches[2]
    if ((Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash -ne $Matches[1]) { throw "Mismatch $file" }
}
```

## Setup, repair and removal

Run setup as the intended standard user. It defaults to `%LOCALAPPDATA%\Programs\MinFrame`. Enter an unused folder on a trusted local fixed drive. Use a short absolute drive path, at most 190 UTF-16 units. Mapped drives, links, junctions, reserved names, parent traversal, drive roots, % and invalid Windows characters are refused. Never install into a shared writable tree. Use the portable ZIP for removable storage.

Start menu integration is included. Desktop, media registration and Explorer verbs are opt-in. Select defaults in Windows Settings → Apps → Default apps. Registration leaves UserChoice untouched. Rerunning setup repairs or updates in place and keeps the previous options unless changed. Uninstall before moving to another folder. Use Installed apps or `Uninstall.exe`. All ordinary removal preserves `%LOCALAPPDATA%\MinFrame` including shortcuts, appearance, presets and placement. There is no history database or automatic data purge.

For scripting, wait for these GUI executables. The example uses a new log and installation folder. Use your actual version. The final argument follows [NSIS command-line conventions](https://nsis.sourceforge.io/Docs/Chapter3.html) with a case-sensitive `/S` and an unquoted, final `/D=` even with spaces. The host also accepts a single quoted path argument. No UAC prompt is required for a writable per-user directory.

```powershell
$setup = (Resolve-Path ./target/dist/MinFrame-0.1.0-dev-windows-x64-setup.exe).Path
$dest = Join-Path $env:LOCALAPPDATA 'Programs\MinFrame'
$log = Join-Path $env:TEMP "MinFrame-test-$([guid]::NewGuid()).log"
$p = Start-Process $setup -ArgumentList "/S /LOG=$log /D=$dest" -Wait -PassThru -WindowStyle Hidden
if ($p.ExitCode) { throw "Setup failed $($p.ExitCode)" }
# Upgrade or repair. Omit /CLOSE to abort on an open player.
Start-Process $setup -ArgumentList '/S /CLOSE' -Wait -PassThru -WindowStyle Hidden
# Run when removal is intended.
Start-Process "$dest\Uninstall.exe" -ArgumentList '/S' -Wait -PassThru -WindowStyle Hidden
```

`/S /PROGRESS` displays progress and exits without a Finish prompt. `/DESKTOP`, `/REGISTER` and `/CONTEXT` enable the optional integrations. `/CLOSE` explicitly authorizes WM_CLOSE for matching installed windows and waits up to 15 seconds per process. No forced termination. Interactive setup otherwise asks first. `/LOG=` must specify a new file under an existing directory. Default logs are `%TEMP%\MinFrame-<pid>-<id>.log` and contain local paths. Preflight failures before log creation only return an exit code in silent mode.

| Exit | Meaning and action |
| --- | --- |
| 0 | The operation completed. Allow up to 10 seconds for final removal of the running uninstaller. |
| 32 | A file or player is busy. Close the installed player, then retry. |
| 87 | Invalid arguments, installation record or target. Inspect the folder and previous transaction. |
| 1602 | User cancelled before commit. Extraction can finish before cancellation is observed. |
| 1603 | Setup or I/O failure. Check the log, permissions, free space and input integrity. |
| 1618 | Another setup instance in this session is active. |

Keep several hundred MiB free for staging and the previous version. Never put other files inside the installation directory. The uninstaller refuses unknown entries. If interrupted, stop running setup, preserve both sibling folders ending in `.MinFrame-new` and `.MinFrame-previous`, and inspect the log and hashes. Rerunning setup restores a marked previous directory when the registered directory is absent. If an extra sibling still exists, move it intact to a trusted backup location after verifying ownership and retry. A hard stop during registry changes may require manual repair. Logs and a small final cleanup engine can remain in Windows Temp. They do not run at startup.

For portable use extract everything together and retain `MinFrame.portable`. Copy `Data` when moving between releases. A failed write probe stops startup. User-initiated exports go where selected. Windows itself can retain normal shell or driver caches.

## Test matrix

- **Disposable CI profile**. `python scripts/test_distribution.py` checks hashes, architecture, shared binary identity, Unicode paths, both shortcuts, optional registration, invalid destinations, refusal of extra files, interrupted rename recovery, silent repair, uninstall and clean reinstall without options. It changes real user registration temporarily. Use a clean account. It refuses detected conflicts. The Python unit suite includes release guard, manifest and playback analysis tests.
- **Interactive Windows desktop**. `python scripts/test_distribution.py --desktop target/media/avc.mkv` needs the local synthetic AVC/AAC fixture, FFmpeg and a usable audio and graphics device. It exercises cancellation, concurrency, silent progress, targeted close, settings isolation, corrupt or absent DLLs and playback. Client captures under `target/installer-*.png` may show local paths. Review before sharing. Also run `./scripts/smoke.ps1` and `cargo test --locked -p minframe --test accessibility -- --ignored`. For an actual older compatible installer repeat with `--previous <verified-old-setup.exe>`. Do not execute arbitrary downloads.
- **Clean Windows 11 x64 VM**. Take a standard-user snapshot with no developer tools, separately copy the four outputs, an AVC/AAC clip and `scripts/test-offline.ps1`, disconnect networking and run `.\test-offline.ps1 -Distribution .\dist -Clip .\video.mp4` from native Windows PowerShell. Check installed and portable launches manually including audio, Open with, Explorer, preserved defaults, kiosk permissions and unplugged removable storage. Repeat a forced interruption in the VM during both extraction and registration. Inspect rollback and retained files. Revert the snapshot.
- **WinGet VM**. Validate the exact stable manifests first. In a disposable VM already configured for trusted local manifests, run `winget install --manifest <version-folder> --silent` with a published, reachable installer. Install a previous real version and run `winget upgrade --manifest <new-version-folder> --silent`. Check `winget list --id DDRMin.MinFrame --exact`, registry version, settings and `winget uninstall --id DDRMin.MinFrame --exact --silent`. A generated YAML file alone cannot test installation.
- **Hardware**. Check keyboard, Narrator, high contrast, light and dark, transparency off, motion off, monitor transitions, scaling and real playback on both CPU vendors. Follow [display qualification](DISPLAY-QUALIFICATION.md) before image-quality or power claims.

## Repository setup and first official release

1. Protect main and `v*` tags with rulesets. Restrict creation and prevent update or deletion. Require review for workflows, pins, licensing and the release guard. Restrict the `windows-release` environment to release tags and require a human reviewer. Permit the pinned official actions and job-scoped GitHub token. CI, builds and WinGet need `contents: read`. Only the draft job needs `contents: write`. The workflow has no cross-repository token. Configure `MINFRAME_SDK_URL` only when safe for every reader, including PR jobs. If no approved mirror exists, packaging on fresh runners fails closed.
2. Complete [dependency review](DEPENDENCIES.md). Replace `packaging/windows/NOTICE.txt` with complete approved application terms, attribution, corresponding-source and relinking instructions. Supply all required materials, extending both the staging and ownership lists if necessary. Put the concise WinGet license name in `approved-license.txt` and evidence including actual source locations, flags, rights and VM reports in `review.md` beside it.
3. Set `workspace.package.version` to `0.1.0` for the first stable version or a reviewed prerelease such as `0.1.0-rc.1`. Refresh workspace lock entries with `cargo check --workspace --offline` and review the diff. Run all local checks and qualify exactly that version. Commit the review only after DDRMin approves it. `packaging/windows/approval.json` must match [release_guard.py](../scripts/release_guard.py). It binds `version`, `reviewer` (DDRMin), lowercase SHA-256 fields `mpv` (SDK ZIP), `nsis` (compiler archive), `cargo_lock`, `notice`, `license`, `evidence` and `artwork` (minframe.ico). The boolean fields `redistribution`, `source_and_relinking`, `isa_baseline`, `offline_vm` and `playback` record actual completed reviews. Source control and environment review provide authorization. The JSON alone cannot establish rights.
4. Run `./scripts/package.ps1 -ReleaseGate` and the matrix on a clean checkout. For stable candidates run `python scripts/winget.py`. Verify final files and obtain approval to push. After review and merge, on the exact approved clean main commit, run `git tag -a v0.1.0 -m "MinFrame 0.1.0"` then `git push origin refs/tags/v0.1.0`. Substitute the exact version if different. Never retarget a released tag.
5. `windows-x64.yml` verifies branch pushes, PRs and manual runs without publishing. `release-windows.yml` verifies protected upstream version tags, commit ancestry, approval, build, package tests and stable manifests. Only validated artifacts cross to the environment-protected draft job. The job rechecks hashes and uses `gh release create --verify-tag --draft`, adding `--prerelease` for suffixes. No overwrite or automatic public publish. Inspect existing drafts after failure. Manually approve the environment, download and verify the draft, and obtain explicit approval before publishing in GitHub. Record runner image and SDK versions because hosted images evolve.
6. `winget.yml` responds to published stable releases. It checks the tag and downloaded installer digest, runs the [official validator](https://learn.microsoft.com/en-us/windows/package-manager/winget/validate) and prepares an artifact for a human PR. Stable jobs require WinGet on the runner. Confirm availability before tagging. No stable submission from a prerelease.
7. Recheck `winget search --id DDRMin.MinFrame --exact`, the publisher namespace and [community repository](https://github.com/microsoft/winget-pkgs) before first submission. Follow the [manifest guide](https://learn.microsoft.com/en-us/windows/package-manager/package/manifest). Fork that repository with your own account. Copy the generated `manifests/d/DDRMin/MinFrame/<version>` folder into a new branch. Run `winget validate --manifest <folder>` and the VM checks. Only with approval, open a PR and address automated review. Repeat for each stable release using the workflow artifact. Confirm acceptance in the catalog separately.

## Optional signing

Unsigned development builds may trigger SmartScreen. Do not bypass Windows protection. On a trusted signing machine provision a code-signing certificate in the current user's certificate store and set `MINFRAME_SIGN_SHA1` to the 40-hex certificate thumbprint. Run packaging with the SDK x64 SignTool and timestamp connectivity. The selector identifies the certificate. Signatures and RFC 3161 timestamps use SHA-256. The script signs the player once, both NSIS workers, maintenance host and setup before final hashes. Never re-sign libmpv. No certificate is required for local evaluation. Hosted jobs are unsigned by default. If enabling CI signing, use a protected signing runner or key service isolated from pull requests, with scoped environment credentials. Never commit or echo a private key.
