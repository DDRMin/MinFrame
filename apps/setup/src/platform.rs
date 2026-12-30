//! Narrow Win32 boundary. Keep a process handle until the selected instance exits.
use super::*;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::{ffi::OsString, os::windows::ffi::OsStringExt};
use windows::{
    Win32::{
        Foundation::*,
        System::{Registry::*, SystemInformation::*, Threading::*},
        UI::Shell::*,
    },
    core::{PCWSTR, PWSTR},
};

pub fn registry(machine: bool, field: &str) -> Result<Option<String>> {
    read_string(
        if machine {
            HKEY_LOCAL_MACHINE
        } else {
            HKEY_CURRENT_USER
        },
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
pub fn program_files() -> Result<PathBuf> {
    known(&FOLDERID_ProgramFilesX64)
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
    let (programs, desktop) = if plan.machine {
        (FOLDERID_CommonPrograms, FOLDERID_PublicDesktop)
    } else {
        (FOLDERID_Programs, FOLDERID_Desktop)
    };
    if (plan.options.ends_with('1')
        && plan.old.ends_with('0')
        && known(&programs)?.join("MinFrame.lnk").try_exists()?)
        || (plan.options.starts_with('1')
            && plan.old.starts_with('0')
            && known(&desktop)?.join("MinFrame.lnk").try_exists()?)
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

pub struct Owned(pub(super) HANDLE);
impl Drop for Owned {
    fn drop(&mut self) {
        // SAFETY: unique owning wrapper for a successful handle acquisition.
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}
pub fn lock(machine: bool) -> Result<Owned> {
    // SAFETY: existence lock only. No ownership transfer or mutex wait.
    unsafe {
        let lock = Owned(CreateMutexW(
            None,
            false,
            if machine {
                w!("Global\\DDRMin.MinFrame.Machine")
            } else {
                w!("Local\\DDRMin.MinFrame.Setup")
            },
        )?);
        if GetLastError() == ERROR_ALREADY_EXISTS {
            return Err(Failure(1618, "Another installation is active.".into()));
        }
        Ok(lock)
    }
}

// A process handle retains its identity across the modal decision. The HWND
// is a non-owning identifier, checked against the process again on the worker.
#[derive(Default)]
pub struct Approved {
    apps: Vec<(OwnedHandle, usize)>,
    resume: bool,
}
impl Approved {
    pub fn is_empty(&self) -> bool {
        self.apps.is_empty()
    }
}

fn running(path: &Path) -> Result<Vec<(OwnedHandle, usize)>> {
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
            let handle = OwnedHandle::from_raw_handle(h.0);
            let mut buf = [0u16; 32768];
            let mut n = buf.len() as u32;
            QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut n)?;
            let image = PathBuf::from(OsString::from_wide(&buf[..n as usize]));
            if image.canonicalize().is_ok_and(|p| p == path) {
                apps.push((handle, hwnd.0 as usize));
            }
        }
    }
    Ok(apps)
}
pub struct Resume {
    state: String,
    file: PathBuf,
}

impl Resume {
    fn decode(data: &[u8]) -> Result<Option<Self>> {
        let bad = || invalid("Could not restore the playback position.");
        let len = data.iter().position(|b| *b == 0).ok_or_else(bad)?;
        let text = std::str::from_utf8(&data[..len]).map_err(|_| bad())?;
        if text == "idle" {
            return Ok(None);
        }
        let (state, path) = text.split_once('\n').ok_or_else(bad)?;
        if handoff::position(state).is_none()
            || !path.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
            || path.get(1..3) != Some(":\\")
            || path[3..].contains(':')
            || path.chars().any(char::is_control)
        {
            return Err(bad());
        }
        Ok(Some(Self {
            state: state.into(),
            file: path.into(),
        }))
    }

    pub fn reopen(&self, dir: &Path) -> Result<()> {
        process::Command::new(dir.join("minframe.exe"))
            .current_dir(dir)
            .arg("--resume-update")
            .arg(&self.state)
            .arg("--")
            .arg(&self.file)
            .spawn()?;
        Ok(())
    }
}

fn supports_resume(hwnd: HWND) -> bool {
    let mut answer = 0;
    // SAFETY: value-only probe. An old window returns zero, a hung one times out.
    unsafe {
        SendMessageTimeoutW(
            hwnd,
            handoff::PROBE,
            WPARAM(0),
            LPARAM(0),
            SMTO_ABORTIFHUNG | SMTO_BLOCK,
            500,
            Some(&mut answer),
        )
        .0 != 0
            && answer == handoff::READY
    }
}

pub fn approve(plan: &Plan, ask: &dyn Fn(Question) -> Result<bool>) -> Result<Approved> {
    if plan.previous.as_ref() != Some(&plan.path) || !plan.path.try_exists()? {
        return Ok(Approved::default());
    }
    transaction::owned(&plan.path)?;
    let image = plan.path.join("minframe.exe");
    if !image.try_exists()? {
        return Ok(Approved::default());
    }
    let apps = running(&image.canonicalize()?)?;
    if apps.is_empty() {
        return Ok(Approved::default());
    }
    let busy = || {
        Failure(
            32,
            "Close this installed copy of MinFrame and retry.".into(),
        )
    };
    if plan.silent && !plan.close {
        return Err(busy());
    }
    let resume = !REMOVE
        && !plan.silent
        && apps
            .iter()
            .all(|(_, hwnd)| supports_resume(HWND(*hwnd as *mut _)));
    let question = if REMOVE {
        Question::ClosePlayer
    } else if resume {
        Question::ResumePlayer
    } else {
        Question::LegacyPlayer
    };
    if !plan.close && !ask(question)? {
        return Err(Failure(1602, "Player close declined.".into()));
    }
    Ok(Approved { apps, resume })
}

pub fn stop(approved: Approved, sessions: &mut Vec<Resume>) -> Result<()> {
    use windows::Win32::System::Memory::*;
    let Approved { apps, resume } = approved;
    let busy = || {
        Failure(
            32,
            "MinFrame did not close. Check the player and try again.".into(),
        )
    };
    // SAFETY: retain process handles through approval and verify window ownership
    // again. Only the nonce crosses the message queue. Hold each mapping until
    // that process has exited, and never pass it to an elevated worker.
    unsafe {
        let mut pending = Vec::new();
        for (h, hwnd) in apps {
            let hwnd = HWND(hwnd as *mut _);
            let process = HANDLE(h.as_raw_handle());
            let mut pid = 0;
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            if GetProcessId(process) != pid || WaitForSingleObject(process, 0) != WAIT_TIMEOUT {
                continue;
            }
            let slot = if resume {
                let token = windows::core::GUID::new()?.to_u128();
                let mem = Owned(CreateFileMappingW(
                    INVALID_HANDLE_VALUE,
                    None,
                    PAGE_READWRITE,
                    0,
                    handoff::SIZE as u32,
                    &handoff::name(token),
                )?);
                if GetLastError() == ERROR_ALREADY_EXISTS {
                    return Err(busy());
                }
                PostMessageW(
                    Some(hwnd),
                    handoff::SAVE_AND_QUIT,
                    WPARAM(token as usize),
                    LPARAM((token >> 64) as isize),
                )
                .map_err(|_| busy())?;
                Some(mem)
            } else {
                PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)).map_err(|_| busy())?;
                None
            };
            pending.push((h, slot));
        }
        let start = std::time::Instant::now();
        let mut blocked = false;
        for (h, slot) in pending {
            let remaining = 15_000u128.saturating_sub(start.elapsed().as_millis());
            if WaitForSingleObject(HANDLE(h.as_raw_handle()), remaining as u32) != WAIT_OBJECT_0 {
                blocked = true;
                continue;
            }
            if let Some(mem) = slot {
                let mut bytes = vec![0; handoff::SIZE];
                handoff::transfer(
                    mem.0,
                    bytes.as_mut_slice().try_into().map_err(|_| busy())?,
                    false,
                )?;
                if let Some(session) = Resume::decode(&bytes)? {
                    sessions.push(session);
                }
            }
        }
        if blocked {
            return Err(busy());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn update_mapping_round_trip() -> std::result::Result<(), Box<dyn std::error::Error>> {
        use windows::Win32::System::Memory::*;
        let name = handoff::name(windows::core::GUID::new()?.to_u128());
        let mut bytes = vec![0u8; handoff::SIZE];
        let record = "playing:42.125\nD:\\Videos\\sample 1.mkv";
        bytes[..record.len()].copy_from_slice(record.as_bytes());
        // SAFETY: use two private handles to a fresh, session-local mapping.
        unsafe {
            let reader = Owned(CreateFileMappingW(
                INVALID_HANDLE_VALUE,
                None,
                PAGE_READWRITE,
                0,
                handoff::SIZE as u32,
                &name,
            )?);
            let writer = Owned(OpenFileMappingW(FILE_MAP_WRITE.0, false, &name)?);
            handoff::transfer(writer.0, bytes.as_mut_slice().try_into()?, true)?;
            drop(writer);
            bytes.fill(0);
            handoff::transfer(reader.0, bytes.as_mut_slice().try_into()?, false)?;
        }
        let saved = Resume::decode(&bytes).unwrap().unwrap();
        assert_eq!(saved.state, "playing:42.125");
        assert_eq!(saved.file, Path::new(r"D:\Videos\sample 1.mkv"));
        Ok(())
    }

    #[test]
    fn handoff_only_accepts_local_files_and_valid_times() {
        let saved = Resume::decode(b"paused:123.5\nD:\\Video\\episode.mkv\0")
            .unwrap()
            .unwrap();
        assert_eq!(saved.state, "paused:123.5");
        assert!(Resume::decode(b"idle\0").unwrap().is_none());
        for invalid in [
            "playing:1\n--smoke\0",
            "paused:NaN\nC:\\a\0",
            "playing:1\n\\\\server\\a\0",
            "idle",
        ] {
            assert!(Resume::decode(invalid.as_bytes()).is_err());
        }
    }
}
