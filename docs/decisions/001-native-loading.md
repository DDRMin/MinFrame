# ADR 001 · Load a verified x64 libmpv at runtime

Accepted for the Windows development prototype.

The available package provides a MinGW import archive. A static import would require a compatible import library and let the loader execute code before application checks. Bind only the used client.h exports dynamically through windows-rs. Windows x64 uses a compatible C calling convention for the verified DLL. Keep allocation ownership on the originating side of the ABI.

The local executable directory is trusted and must be access-controlled. Do not search PATH, the current directory or a media directory. Hold a read-only file handle denying mutation while checking the exact image and using it. Restrict dependencies with [LoadLibraryExW](https://learn.microsoft.com/en-us/windows/win32/api/libloaderapi/nf-libloaderapi-loadlibraryexw). Fail on missing symbols or incompatible client API. Tests and builds require no DLL.

Hashing 134,612,992 bytes has a startup cost. The development pin prevents arbitrary replacements. Revisit compliant library replacement and distribution with DDRMin before shipping. See [dependencies](../DEPENDENCIES.md).
