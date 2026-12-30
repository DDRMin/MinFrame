//! MinFrame Windows entry point.

mod desktop;
mod storage;
use player_core::Config;
use std::{env, process::ExitCode};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("level=error message={error:?}");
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
    if let Err(error) = storage::initialize() {
        if !options.smoke && !options.diagnostics {
            use windows::{
                Win32::UI::WindowsAndMessaging::*,
                core::{HSTRING, w},
            };
            // SAFETY: the synchronous alert borrows temporary UTF-16 strings.
            unsafe {
                MessageBoxW(
                    None,
                    &HSTRING::from(&error),
                    w!("MinFrame settings"),
                    MB_ICONERROR,
                );
            }
        }
        return Err(error);
    }
    desktop::run(files, config.settings()?, options).map_err(|e| e.to_string())
}
