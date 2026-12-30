# Using your own libmpv on Windows x64

MinFrame permits modification, replacement, relinking and reverse engineering for debugging library modifications. There is no publisher key requirement. The official SDK, staging, CI and installer always require the original SHA-256. A local exception applies only to the library the current Windows user chose. The helper is in the application source archive.

1. Close MinFrame. Extract a separate portable copy in a private writable directory on a local drive. Save the original DLL outside it. Use a self-contained native AMD64 PE32+ DLL with compatible client API 2.7 or newer in major 2, the required exports, Windows system imports and the playback capabilities you use. Build and inspect it yourself, including its licenses and ISA. A DLL can execute arbitrary code before the runtime API check.
2. Record its SHA-256 in your trusted build directory. Copy it as libmpv-2.dll beside minframe.exe. Do not use links. With Python 3.11+, PowerShell 7 and MSVC x64 tools, run the following from the application source root. Use your own paths.

```powershell
$pin = (Get-FileHash -LiteralPath 'D:\my-build\libmpv-2.dll' -Algorithm SHA256).Hash
python scripts/user_libmpv.py --approve 'D:\my-player\libmpv-2.dll' --sha256 $pin
```

3. Start that copy normally. The helper checks architecture, imports and exports and stores one REG_SZ named by the lowercase digest under HKCU\Software\DDRMin\MinFrame\UserLibraries. The data is the exact canonical DLL path with the Windows extended path prefix. The loader never searches the registry for a file. It hashes the locked neighboring file and accepts the official digest or the exact local path and digest pair. There is one path per digest. Moving or changing a custom build requires new approval.
4. To undo, close that player, run `python scripts/user_libmpv.py --revoke --sha256 $pin` and restore the original file. Revoke old entries when retiring a copy. Portable data does not carry trust to a new machine. Repairs and upgrades can restore the official DLL.

Alternatively rebuild the GPL application with your chosen digest in crates/mpv-backend/src/loader.rs and run the resulting player in a private folder. Keep your separate build out of official staging. No change to a machine policy or default app is needed. Rebuilding individual statically linked components inside the SDK also requires the matching native sources and build inputs. Those are still incomplete for this snapshot.
