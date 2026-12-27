//! MinFrame Windows entry point.

mod desktop;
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
    let mut smoke = false;
    let mut file = None;
    while let Some(arg) = args.next() {
        if arg == "--profile" {
            config.profile = args
                .next()
                .and_then(|s| s.into_string().ok())
                .ok_or("missing profile")?
                .parse()?;
        } else if arg == "--smoke" {
            smoke = true;
        } else if file.replace(arg).is_some() {
            return Err("expected one local media file".into());
        }
    }
    let file = file
        .ok_or("usage: minframe [--profile balanced|performance|battery-saver] [--smoke] FILE")?;
    let media = player_core::Media::open(file)?;
    desktop::run(media, config.settings()?, smoke).map_err(|e| e.to_string())
}
