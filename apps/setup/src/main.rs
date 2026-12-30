//! Windows UI and transaction supervisor. NSIS owns extraction and shell integration.
#![windows_subsystem = "windows"]
#[path = "../../handoff.rs"]
mod handoff;
mod machine;
mod platform;
mod transaction;
mod ui;
mod version;
use version::Action;

#[derive(Clone, Copy)]
enum Question {
    ClosePlayer,
    ResumePlayer,
    LegacyPlayer,
    RetryFiles,
}

use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process,
};
use windows::{
    Win32::{System::LibraryLoader::*, UI::WindowsAndMessaging::*},
    core::{HSTRING, w},
};

include!(concat!(env!("OUT_DIR"), "/bundle.rs"));
const VERSION: &str = env!("CARGO_PKG_VERSION");
const TITLE: &str = "MinFrame Setup";
type Result<T> = std::result::Result<T, Failure>;
#[derive(Debug)]
struct Failure(i32, String);
impl From<io::Error> for Failure {
    fn from(e: io::Error) -> Self {
        Self(1603, e.to_string())
    }
}
impl From<windows::core::Error> for Failure {
    fn from(e: windows::core::Error) -> Self {
        Self(1603, e.to_string())
    }
}
fn invalid(s: &str) -> Failure {
    Failure(87, s.into())
}

#[derive(Clone)]
struct Plan {
    path: PathBuf,
    machine: bool,
    previous: Option<PathBuf>,
    version: String,
    old: String,
    options: String,
    silent: bool,
    progress: bool,
    close: bool,
    log: PathBuf,
}
impl Plan {
    fn load(machine: bool) -> Result<Self> {
        let previous = platform::registry(machine, "InstallLocation")?.map(PathBuf::from);
        let version = platform::registry(machine, "DisplayVersion")?.unwrap_or_default();
        let old = match (previous.is_some(), platform::registry(machine, "Options")?) {
            (false, _) => "0000".to_string(),
            (true, options) => {
                let mut value = options.unwrap_or_else(|| "000".into());
                // Previous releases always installed a Start menu shortcut.
                if value.len() == 3 {
                    value.push('1');
                }
                if !valid_options(&value) {
                    return Err(invalid("Invalid previous installation options."));
                }
                value
            }
        };
        let path = if machine {
            let fixed = platform::program_files()?.join("MinFrame");
            if previous.as_ref().is_some_and(|p| p != &fixed) {
                return Err(invalid("Invalid all-users installation folder."));
            }
            fixed
        } else {
            previous
                .clone()
                .unwrap_or(platform::local()?.join("Programs\\MinFrame"))
        };
        let options = if previous.is_none() {
            "0001".to_owned()
        } else {
            old.clone()
        };
        Ok(Self {
            machine,
            path,
            previous,
            version,
            options,
            old,
            silent: false,
            progress: false,
            close: false,
            log: env::temp_dir().join(format!(
                "MinFrame-{}-{}.log",
                process::id(),
                windows::core::GUID::new()?.to_u128()
            )),
        })
    }

    fn parse(args: &[String]) -> Result<Self> {
        let all = args
            .iter()
            .take_while(|s| !s.starts_with("/D="))
            .any(|s| s == "/ALLUSERS");
        let machine = all
            || if REMOVE {
                env::current_exe()?.parent()
                    == Some(platform::program_files()?.join("MinFrame").as_path())
            } else {
                platform::registry(false, "InstallLocation")?.is_none()
                    && platform::registry(true, "InstallLocation")?.is_some()
            };
        let mut p = Self::load(machine)?;
        for (i, arg) in args.iter().enumerate() {
            match arg.as_str() {
                "/ALLUSERS" if !REMOVE => (),
                "/NOSTARTMENU" if !REMOVE => p.options.replace_range(3..4, "0"),
                "/STARTMENU" if !REMOVE => p.options.replace_range(3..4, "1"),
                "/S" => p.silent = true,
                "/PROGRESS" => p.progress = true,
                "/CLOSE" => p.close = true,
                "/DESKTOP" if !REMOVE => p.options.replace_range(0..1, "1"),
                "/REGISTER" if !REMOVE => p.options.replace_range(1..2, "1"),
                "/CONTEXT" if !REMOVE => p.options.replace_range(2..3, "1"),
                _ if arg.starts_with("/LOG=") => p.log = PathBuf::from(&arg[5..]),
                _ if arg.starts_with("/D=") && !REMOVE && !machine => {
                    p.path = PathBuf::from(
                        std::iter::once(&arg[3..])
                            .chain(args[i + 1..].iter().map(String::as_str))
                            .collect::<Vec<_>>()
                            .join(" "),
                    );
                    break;
                }
                _ => {
                    return Err(invalid(
                        "Use /S [/PROGRESS] [/CLOSE] [/LOG=path] and put /D=folder last.",
                    ));
                }
            }
        }
        if p.progress && !p.silent {
            return Err(invalid("/PROGRESS requires /S."));
        }
        if REMOVE
            && (p.previous.is_none() || env::current_exe()?.parent() != Some(p.path.as_path()))
        {
            return Err(invalid(
                "Run Uninstall.exe from the registered MinFrame folder.",
            ));
        }
        Ok(p)
    }
}

fn valid_options(options: &str) -> bool {
    options.len() == 4 && options.bytes().all(|b| matches!(b, b'0' | b'1'))
}

fn run(args: &[String]) -> Result<()> {
    // SAFETY: process-local DLL search restriction before any shell work.
    unsafe {
        SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32)?;
    }
    platform::native()?;

    if ENGINE.is_empty() {
        return Err(invalid(
            "Run scripts/package.ps1 to build the offline installer.",
        ));
    }
    if let [silent, arg] = args
        && silent == "/S"
        && let Some(options) = arg.strip_prefix("/MACHINE-WORK=")
    {
        return machine::worker(options);
    }
    let _lock = platform::lock(false)?;
    let plan = Plan::parse(args)?;
    let mut log = fs::File::create_new(&plan.log)?;
    writeln!(
        log,
        "MinFrame {VERSION} uninstall={REMOVE} path={}",
        plan.path.display()
    )?;
    let action = version::action(
        plan.previous.as_ref().map(|_| plan.version.as_str()),
        VERSION,
        REMOVE,
    );
    writeln!(log, "operation={action:?} installed={:?}", plan.version)?;
    let result = if matches!(action, Action::Newer | Action::Unknown) {
        if !plan.silent {
            ui::blocked(action, &plan.version)?;
        }
        Err(Failure(
            1638,
            "Newer or unrecognized installed version. No changes made.".into(),
        ))
    } else if plan.silent && !plan.progress {
        transaction::execute(
            &plan,
            platform::approve(&plan, &|_| Ok(false))?,
            &mut log,
            &|_, _| {},
            &Default::default(),
            &|_| Ok(false),
        )
        .map(|_| ())
    } else {
        ui::show(plan.clone(), log.try_clone()?, action)
    };
    if REMOVE && !plan.machine && result.is_ok() {
        transaction::retire(&plan.path, false)?;
    }
    writeln!(log, "result={result:?}")?;
    result
}
fn main() {
    let args: Vec<_> = env::args_os()
        .skip(1)
        .map(|s| s.to_string_lossy().into_owned())
        .collect();
    if let Err(Failure(code, text)) = run(&args) {
        if !args.iter().any(|s| s == "/S") && !matches!(code, 1602 | 1638) {
            // SAFETY: synchronous dialog copies both valid strings before returning.
            unsafe {
                MessageBoxW(
                    None,
                    &HSTRING::from(text),
                    w!("MinFrame Setup"),
                    MB_ICONERROR,
                );
            }
        }
        process::exit(code);
    }
}

fn validate(path: &Path) -> Result<()> {
    let s = path
        .to_str()
        .ok_or_else(|| invalid("Invalid folder name."))?;
    if s.encode_utf16().count() > 190
        || !s.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
        || !s.get(1..3).is_some_and(|v| v == ":\\")
        || s[3..].split('\\').any(|part| {
            let stem = part
                .split('.')
                .next()
                .unwrap_or_default()
                .to_ascii_uppercase();
            part.is_empty()
                || part.ends_with([' ', '.'])
                || part
                    .chars()
                    .any(|c| c.is_control() || "<>:\"/|?*%".contains(c))
                || matches!(
                    stem.as_str(),
                    "CON" | "AUX" | "PRN" | "NUL" | "CONIN$" | "CONOUT$"
                )
                || (stem.len() == 4
                    && (stem.starts_with("COM") || stem.starts_with("LPT"))
                    && stem.as_bytes()[3].is_ascii_digit())
        })
    {
        return Err(invalid(
            "Choose a new folder on a local drive. Use an absolute path of up to 190 characters.",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn options_are_four_binary_flags() {
        assert!(valid_options("0001") && valid_options("1110"));
        for s in ["", "111", "11110", "1a11"] {
            assert!(!valid_options(s));
        }
    }
    #[test]
    fn local_only() {
        for bad in [
            r"C:\",
            r"C:\..\Media",
            r"C:\x:ads",
            r"\\host\x",
            r"C:\NUL.txt",
            r"C:\space. ",
            r"C:\COM1",
            "relative",
            r"C:\a/b",
        ] {
            assert!(validate(Path::new(bad)).is_err(), "{bad}");
        }
        assert!(validate(Path::new(r"D:\视频 Player\MinFrame")).is_ok());
    }
}
