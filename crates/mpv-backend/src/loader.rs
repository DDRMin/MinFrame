//! Load the official libmpv or an explicitly approved local build (ADR 007).
use sha2::{Digest, Sha256};
use std::{
    fs::{File, OpenOptions},
    io::{Read, Seek, SeekFrom},
    os::windows::{ffi::OsStrExt, fs::OpenOptionsExt},
    path::{Path, PathBuf},
};
use windows::{
    Win32::{
        Foundation::{FreeLibrary, HMODULE},
        System::{LibraryLoader::*, Registry::*},
    },
    core::{HSTRING, PCSTR, PCWSTR, w},
};

const HASH: &str = "bc2bd6489ac7fdaa8dbea2313cdecee743cf2df1f05598ae678d3abcc5a649d1";

fn dll_path(exe: &Path) -> Result<PathBuf, String> {
    Ok(exe
        .parent()
        .ok_or("no executable directory")?
        .join("libmpv-2.dll"))
}

fn check_pe(file: &mut (impl Read + Seek)) -> Result<(), String> {
    let invalid = "expected an AMD64 PE32+ DLL";
    let mut dos = [0u8; 64];
    file.read_exact(&mut dos).map_err(|_| invalid)?;
    if &dos[..2] != b"MZ" {
        return Err(invalid.into());
    }
    let offset = u32::from_le_bytes([dos[60], dos[61], dos[62], dos[63]]);
    if offset < 64 {
        return Err(invalid.into());
    }
    file.seek(SeekFrom::Start(offset.into()))
        .map_err(|_| invalid)?;
    let mut pe = [0u8; 26];
    file.read_exact(&mut pe).map_err(|_| invalid)?;
    if &pe[..4] != b"PE\0\0"
        || pe[4..6] != [0x64, 0x86]
        || pe[23] & 0x20 == 0
        || u16::from_le_bytes([pe[20], pe[21]]) < 112
        || pe[24..] != [0x0b, 0x02]
    {
        return Err(invalid.into());
    }
    Ok(())
}

fn user_approved(path: &Path, hash: &str) -> bool {
    let Ok(canonical) = path.canonicalize() else {
        return false;
    };
    let expected: Vec<_> = canonical.as_os_str().encode_wide().chain([0]).collect();
    let mut value = vec![0u16; expected.len()];
    let mut bytes = std::mem::size_of_val(value.as_slice()) as u32;
    // SAFETY: size is in bytes, value is writable for the whole call. Both
    // strings are terminated. Read only the value named by the measured hash.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!(r"Software\DDRMin\MinFrame\UserLibraries"),
            &HSTRING::from(hash),
            RRF_RT_REG_SZ,
            None,
            Some(value.as_mut_ptr().cast()),
            Some(&mut bytes),
        )
    };
    status.is_ok() && value == expected
}

fn trusted(path: &Path, hash: &str, approval: impl FnOnce(&Path, &str) -> bool) -> bool {
    hash == HASH || approval(path, hash)
}

fn verified_file(path: &Path) -> Result<File, String> {
    // FILE_SHARE_READ only. Keep writers and deleters out through FreeLibrary.
    let mut file = OpenOptions::new()
        .read(true)
        .share_mode(1)
        .open(path)
        .map_err(|e| format!("cannot open {}: {e}. Run scripts/stage.ps1", path.display()))?;
    check_pe(&mut file)?;
    file.rewind().map_err(|e| e.to_string())?;
    let mut hash = Sha256::new();
    std::io::copy(&mut file, &mut hash).map_err(|e| e.to_string())?;
    if !trusted(path, &format!("{:x}", hash.finalize()), user_approved) {
        return Err(
            "libmpv SHA-256 mismatch. Restore the official DLL or see scripts/user_libmpv.py for local builds".into(),
        );
    }
    Ok(file)
}

pub(super) struct Library {
    module: HMODULE,
    _file: File,
}
impl Library {
    pub(super) fn open() -> Result<Self, String> {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let path = dll_path(&exe)?;
        if path.is_symlink() {
            return Err("libmpv must be installed directly beside minframe.exe".into());
        }
        let file = verified_file(&path)?;
        let wide: Vec<_> = path.as_os_str().encode_wide().chain([0]).collect();
        // SAFETY: absolute, terminated path in the trusted install directory.
        // The locked, reviewed DLL imports only OS modules. Restrict delayed loads too.
        let module = unsafe {
            SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32).map_err(|e| e.to_string())?;
            LoadLibraryExW(PCWSTR(wide.as_ptr()), None, LOAD_LIBRARY_SEARCH_SYSTEM32)
        }
        .map_err(|e| format!("loading {}: {e}", path.display()))?;
        Ok(Self {
            module,
            _file: file,
        })
    }
    pub(super) fn symbol(
        &self,
        name: &'static std::ffi::CStr,
    ) -> Result<unsafe extern "system" fn() -> isize, String> {
        // SAFETY: the module is live, name is terminated. Only Api stores the result,
        // together with its owning Library, using the pinned client.h signatures.
        unsafe { GetProcAddress(self.module, PCSTR(name.as_ptr().cast())) }
            .ok_or_else(|| format!("missing libmpv export {name:?}"))
    }
}
impl Drop for Library {
    fn drop(&mut self) {
        // SAFETY: single owned loader reference, all clients have terminated.
        unsafe {
            let _ = FreeLibrary(self.module);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;
    fn fixture() -> Vec<u8> {
        let mut b = vec![0; 256];
        b[..2].copy_from_slice(b"MZ");
        b[60] = 64;
        b[64..70].copy_from_slice(b"PE\0\0\x64\x86");
        b[84] = 240;
        b[87] = 32;
        b[88..90].copy_from_slice(&[11, 2]);
        b
    }
    #[test]
    fn architecture() {
        let valid = fixture();
        assert!(check_pe(&mut Cursor::new(&valid)).is_ok());
        for (index, value) in [
            (0, 0),
            (60, 255),
            (64, 0),
            (68, 0x4c),
            (69, 0xaa),
            (87, 0),
            (89, 1),
        ] {
            let mut bad = fixture();
            bad[index] = value;
            assert!(check_pe(&mut Cursor::new(bad)).is_err());
        }
        for len in 0..90 {
            assert!(check_pe(&mut Cursor::new(&valid[..len])).is_err())
        }
    }
    #[test]
    fn approval_is_bound_to_path_and_digest() {
        let path = Path::new(r"C:\Player\libmpv-2.dll");
        let hash = "a".repeat(64);
        let approve = |p: &Path, h: &str| p == path && h == hash;
        assert!(trusted(path, HASH, |_, _| panic!(
            "official pin queried registry"
        )));
        assert!(trusted(path, &hash, approve));
        assert!(!trusted(path, &"b".repeat(64), approve));
        assert!(!trusted(Path::new("other"), &hash, approve));
    }
    #[test]
    fn discovery_and_integrity() {
        let dir = std::env::temp_dir().join(format!("minframe-test-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let path = dll_path(&dir.join("minframe.exe")).unwrap();
        assert_eq!(path, dir.join("libmpv-2.dll"));
        assert!(verified_file(&path).unwrap_err().contains("cannot open"));
        std::fs::write(&path, fixture()).unwrap();
        assert!(verified_file(&path).unwrap_err().contains("SHA-256"));
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
}
