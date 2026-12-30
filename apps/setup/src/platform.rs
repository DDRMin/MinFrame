//! Narrow Win32 boundary. Keep a process handle until the selected instance exits.
use super::*;
use std::{ffi::OsString, os::windows::ffi::OsStringExt};
use windows::{
    Win32::{
        Foundation::*,
        System::{Registry::*, SystemInformation::*, Threading::*},
        UI::Shell::*,
    },
    core::{PCWSTR, PWSTR},
};

pub fn registry(field: &str) -> Result<Option<String>> {
    read_string(
        HKEY_CURRENT_USER,
        w!("Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\DDRMin.MinFrame"),
        field,
    )
}
fn read_string(root: HKEY, key: PCWSTR, field: &str) -> Result<Option<String>> {
    let mut buf = [0u16; 512];
    let mut size = size_of_val(&buf) as u32;
    // SAFETY: bounded REG_SZ read into a writable UTF-16 buffer. Size is in bytes.
    let status = unsafe {
        RegGetValueW(
            root,
            key,
            &HSTRING::from(field),
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr().cast()),
            Some(&mut size),
        )
    };
    if status == ERROR_FILE_NOT_FOUND {
        return Ok(None);
    }
    status.ok()?;
    Ok(Some(
        String::from_utf16(&buf[..(size as usize / 2).saturating_sub(1)])
            .map_err(|_| invalid("Malformed installation record."))?,
    ))
}
pub fn local() -> Result<PathBuf> {
    known(&FOLDERID_LocalAppData)
}
fn known(id: &windows::core::GUID) -> Result<PathBuf> {
    // SAFETY: the known folder path is copied before freeing its COM allocation.
    unsafe {
        let s = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None)?;
        let path = PathBuf::from(OsString::from_wide(s.as_wide()));
        windows::Win32::System::Com::CoTaskMemFree(Some(s.0.cast()));
        Ok(path)
    }
}
pub fn native() -> Result<()> {
    let build = read_string(
        HKEY_LOCAL_MACHINE,
        w!("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion"),
        "CurrentBuildNumber",
    )?
    .and_then(|s| s.parse::<u32>().ok())
    .unwrap_or_default();
    let mut machine = IMAGE_FILE_MACHINE_UNKNOWN;
    let mut host = machine;
    // SAFETY: current pseudo-handle and two live scalar outputs.
    unsafe { IsWow64Process2(GetCurrentProcess(), &mut machine, Some(&mut host))? };
    if build < 22000 || host != IMAGE_FILE_MACHINE_AMD64 || machine != IMAGE_FILE_MACHINE_UNKNOWN {
        return Err(invalid("MinFrame requires native Windows 11 x64."));
    }
    Ok(())
}

pub fn check_shortcuts(plan: &Plan) -> Result<()> {
    if (plan.previous.is_none()
        && known(&FOLDERID_Programs)?
            .join("MinFrame.lnk")
            .try_exists()?)
        || (plan.options.starts_with('1')
            && plan.old.starts_with('0')
            && known(&FOLDERID_Desktop)?
                .join("MinFrame.lnk")
                .try_exists()?)
    {
        return Err(invalid(
            "Move the existing MinFrame shortcut before installing.",
        ));
    }
    Ok(())
}
pub fn refresh() {
    // SAFETY: association-change notification does not take item pointers.
    unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None) }
}

pub struct Owned(HANDLE);
impl Drop for Owned {
    fn drop(&mut self) {
        // SAFETY: unique owning wrapper for a successful handle acquisition.
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}
pub fn lock() -> Result<Owned> {
    // SAFETY: existence lock only. No ownership transfer or mutex wait.
    unsafe {
        let lock = Owned(CreateMutexW(
            None,
            false,
            w!("Local\\DDRMin.MinFrame.Setup"),
        )?);
        if GetLastError() == ERROR_ALREADY_EXISTS {
            return Err(Failure(1618, "Another installation is active.".into()));
        }
        Ok(lock)
    }
}

fn running(path: &Path) -> Result<Vec<(Owned, HWND)>> {
    let mut apps = Vec::new();
    let mut prev = None;
    // SAFETY: enumerate only MinFrame windows. Retain the opened process, check
    // its full image path and recheck HWND ownership before requesting close.
    unsafe {
        while let Ok(hwnd) = FindWindowExW(None, prev, w!("MinFrame.Window"), PCWSTR::null()) {
            prev = Some(hwnd);
            let mut pid = 0;
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            let Ok(h) = OpenProcess(
                PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE,
                false,
                pid,
            ) else {
                continue;
            };
            let handle = Owned(h);
            let mut buf = [0u16; 32768];
            let mut n = buf.len() as u32;
            QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut n)?;
            let image = PathBuf::from(OsString::from_wide(&buf[..n as usize]));
            if image.canonicalize().is_ok_and(|p| p == path) {
                apps.push((handle, hwnd));
            }
        }
    }
    Ok(apps)
}
pub fn stop(plan: &Plan, ask: &dyn Fn(Question) -> Result<bool>) -> Result<()> {
    let image = plan.path.join("minframe.exe");
    if !image.try_exists()? {
        return Ok(());
    }
    let apps = running(&image.canonicalize()?)?;
    if apps.is_empty() {
        return Ok(());
    }
    let busy = || {
        Failure(
            32,
            "Close this installed copy of MinFrame and retry.".into(),
        )
    };
    if !plan.close {
        if plan.silent {
            return Err(busy());
        }
        if !ask(Question::ClosePlayer)? {
            return Err(Failure(1602, "Player close declined.".into()));
        }
    }
    // SAFETY: retain process handles across the prompt. Only post WM_CLOSE to
    // matching live windows, and require a signalled process before continuing.
    unsafe {
        for (h, hwnd) in &apps {
            let mut pid = 0;
            GetWindowThreadProcessId(*hwnd, Some(&mut pid));
            if GetProcessId(h.0) == pid && WaitForSingleObject(h.0, 0) == WAIT_TIMEOUT {
                PostMessageW(Some(*hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)).map_err(|_| busy())?;
            }
        }
        let start = std::time::Instant::now();
        for (h, _) in apps {
            let remaining = 15_000u128.saturating_sub(start.elapsed().as_millis());
            if WaitForSingleObject(h.0, remaining as u32) != WAIT_OBJECT_0 {
                return Err(busy());
            }
        }
    }
    Ok(())
}
