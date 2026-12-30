//! Narrow UAC boundary. Only the original process interacts with the player.
use super::*;
use windows::Win32::{
    Foundation::*,
    System::{Com::*, Threading::*},
    UI::Shell::*,
};

pub fn worker(options: &str) -> Result<()> {
    // SAFETY: query membership of the current effective token.
    if !valid_options(options) || !unsafe { IsUserAnAdmin().as_bool() } {
        return Err(invalid("All-users setup requires administrator approval."));
    }
    let _lock = platform::lock(true)?;
    let mut p = Plan::load(true)?;
    if REMOVE && (p.previous.is_none() || env::current_exe()?.parent() != Some(p.path.as_path())) {
        return Err(invalid("Run the registered all-users uninstaller."));
    }
    if matches!(
        version::action(
            p.previous.as_ref().map(|_| p.version.as_str()),
            VERSION,
            REMOVE
        ),
        Action::Newer | Action::Unknown
    ) {
        return Err(Failure(1638, "Incompatible installed version.".into()));
    }
    p.options = options.into();
    p.silent = true;
    // Elevated code never writes to a supplied log or opens a user's media.
    transaction::apply(
        &p,
        &mut io::sink(),
        &|_, _| {},
        &Default::default(),
        &|_| Ok(false),
    )?;
    if REMOVE {
        transaction::retire(&p.path, true)?;
    }
    Ok(())
}

pub fn elevate(options: &str) -> Result<()> {
    if !valid_options(options) {
        return Err(invalid("Invalid all-users setup options."));
    }
    let file = HSTRING::from(env::current_exe()?.as_os_str());
    let args = HSTRING::from(format!("/S /MACHINE-WORK={options}"));
    let directory = HSTRING::from(platform::program_files()?.as_os_str());
    // SAFETY: all three strings live through the call. Use the native runas verb
    // on this executable, with four binary digits and no shell command string.
    // Balance the worker's COM initialization and own the returned process.
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let mut info = SHELLEXECUTEINFOW {
            cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
            fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
            lpVerb: w!("runas"),
            lpFile: windows::core::PCWSTR(file.as_ptr()),
            lpParameters: windows::core::PCWSTR(args.as_ptr()),
            lpDirectory: windows::core::PCWSTR(directory.as_ptr()),
            nShow: SW_HIDE.0,
            ..Default::default()
        };
        let result = ShellExecuteExW(&mut info);
        CoUninitialize();
        if let Err(e) = result {
            if e.code() == ERROR_CANCELLED.to_hresult() {
                return Err(Failure(1602, "Administrator approval cancelled.".into()));
            }
            return Err(e.into());
        }
        if info.hProcess.is_invalid() {
            return Err(invalid("Could not start all-users setup."));
        }
        let process = platform::Owned(info.hProcess);
        if WaitForSingleObject(process.0, INFINITE) != WAIT_OBJECT_0 {
            return Err(io::Error::last_os_error().into());
        }
        let mut code = 0;
        GetExitCodeProcess(process.0, &mut code)?;
        match code {
            0 => Ok(()),
            32 => Err(Failure(
                32,
                "Close MinFrame in every signed-in account and retry.".into(),
            )),
            _ => Err(Failure(
                code as i32,
                format!(
                    "All-users setup failed (code {code}). Check folder access and free space."
                ),
            )),
        }
    }
}
