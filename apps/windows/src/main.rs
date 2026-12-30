//! MinFrame Windows entry point.
#![windows_subsystem = "windows"]

mod desktop;
#[path = "../../handoff.rs"]
mod handoff;
mod storage;
use player_core::Config;
use std::{env, process::ExitCode};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("level=error message={error:?}");
            // Explorer launches have no stderr. Keep redirected probes noninteractive.
            use std::os::windows::io::AsRawHandle;
            if std::io::stderr().as_raw_handle().is_null()
                && !env::args_os()
                    .skip(1)
                    .take_while(|arg| arg != "--")
                    .any(|arg| {
                        matches!(
                            arg.to_str(),
                            Some(
                                "--smoke"
                                    | "--diagnostics"
                                    | "--idle-test"
                                    | "--recover-test"
                                    | "--profile-memory"
                            )
                        )
                    })
            {
                use windows::{
                    Win32::UI::WindowsAndMessaging::*,
                    core::{HSTRING, w},
                };
                // SAFETY: the synchronous alert borrows both strings only for this call.
                unsafe {
                    MessageBoxW(None, &HSTRING::from(error), w!("MinFrame"), MB_ICONERROR);
                }
            }
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let mut args = env::args_os().skip(1);
    let mut config = Config::default();
    let mut options = desktop::Options::default();
    let mut files = Vec::new();
    let mut literal = false;
    while let Some(arg) = args.next() {
        if literal {
            files.push(player_core::Media::open(arg)?);
        } else if arg == "--" {
            literal = true;
        } else if arg == "--profile" {
            config.profile = args
                .next()
                .and_then(|s| s.into_string().ok())
                .ok_or("missing profile")?
                .parse()?;
        } else if arg == "--resume-update" {
            options.resume = Some(
                args.next()
                    .and_then(|s| s.into_string().ok())
                    .and_then(|s| handoff::position(&s))
                    .ok_or("invalid resume position")?,
            );
        } else if arg == "--smoke" {
            options.smoke = true;
        } else if arg == "--diagnostics" {
            options.diagnostics = true;
        } else if arg == "--idle-test" {
            options.idle = true;
        } else if arg == "--profile-memory" {
            options.memory = true;
        } else if arg == "--recover-test" {
            options.recover = true;
        } else if arg.to_string_lossy().starts_with("--") {
            return Err(format!("unknown option {arg:?}"));
        } else {
            files.push(player_core::Media::open(arg)?);
        }
    }
    if files.is_empty() && (options.smoke || options.recover || options.idle) {
        return Err("usage: minframe [--profile balanced|performance|battery-saver] [--diagnostics] FILE [FILE ...]".into());
    }
    if options.resume.is_some() && files.len() != 1 {
        return Err("resuming requires exactly one local file".into());
    }
    storage::initialize()?;
    desktop::run(files, config.settings()?, options).map_err(|e| e.to_string())
}
