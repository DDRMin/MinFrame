use super::*;
use sha2::{Digest, Sha256};
use std::{
    fs::{File, OpenOptions},
    os::windows::fs::{MetadataExt, OpenOptionsExt},
    process::Command,
    sync::atomic::{AtomicBool, Ordering},
};
use windows::Win32::Storage::FileSystem::{FILE_ATTRIBUTE_REPARSE_POINT, GetDriveTypeW};

const FILES: &[&str] = &[
    "minframe.exe",
    "libmpv-2.dll",
    "Uninstall.exe",
    "NOTICE.txt",
    "LICENSE",
    "LICENSES.zip",
    "THIRD_PARTY_NOTICES.md",
    "ARTWORK.md",
    "sdk-audit.json",
    "LIBRARY-REPLACEMENT.md",
    "Rust-licenses.txt",
    "dependencies.json",
    "build-details.md",
    "LICENSE.LGPL",
    "NSIS-COPYING.txt",
    "MinFrame.install",
];
fn direct(path: &Path) -> Result<()> {
    for part in path.ancestors() {
        match part.symlink_metadata() {
            Ok(m) if m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT.0 != 0 => {
                return Err(invalid("Choose a folder without links or junctions."));
            }
            Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e.into()),
            _ => {}
        }
    }
    Ok(())
}
pub(super) fn owned(path: &Path) -> Result<()> {
    direct(path)?;
    let marker = path.join("MinFrame.install");
    direct(&marker)?;
    if marker.metadata()?.len() != 17 || fs::read(marker)? != b"DDRMin.MinFrame/1" {
        return Err(invalid("Unrecognized installation folder."));
    }
    for item in fs::read_dir(path)? {
        let item = item?;
        if !item.file_type()?.is_file() || !FILES.iter().any(|n| item.file_name() == *n) {
            return Err(invalid(
                "Move additional files out of the installation folder first.",
            ));
        }
        direct(&item.path())?;
    }
    Ok(())
}
fn clear(path: &Path, keep_host: bool) -> Result<()> {
    for name in FILES {
        if keep_host && *name == "Uninstall.exe" {
            continue;
        }
        let file = path.join(name);
        if file.try_exists()? {
            fs::remove_file(file)?
        }
    }
    if !keep_host {
        fs::remove_dir(path)?
    }
    Ok(())
}
fn hash(file: &mut File) -> io::Result<String> {
    let mut sha = Sha256::new();
    io::copy(file, &mut sha)?;
    Ok(format!("{:x}", sha.finalize()))
}
fn locked(path: &Path) -> io::Result<File> {
    OpenOptions::new().read(true).share_mode(1).open(path)
}

struct Engine {
    dir: PathBuf,
    guard: Option<File>,
    machine: bool,
}
impl Engine {
    fn open(machine: bool) -> Result<Self> {
        let root = if machine {
            platform::program_files()?
        } else {
            env::temp_dir()
        };
        let dir = root.join(format!(
            "MinFrame-{}-{}",
            process::id(),
            windows::core::GUID::new()?.to_u128()
        ));
        fs::create_dir(&dir)?;
        let mut this = Self {
            dir,
            guard: None,
            machine,
        };
        let path = this.dir.join("engine.exe");
        File::create_new(&path)?.write_all(ENGINE)?;
        let mut file = locked(&path)?;
        if hash(&mut file)? != format!("{:x}", Sha256::digest(ENGINE)) {
            return Err(invalid(
                "Installation engine changed. Obtain a fresh installer.",
            ));
        }
        this.guard = Some(file);
        Ok(this)
    }
    fn run(&self, op: &str, path: &Path, options: &str, old: &str, version: &str) -> Result<()> {
        let mut command = Command::new(self.dir.join("engine.exe"));
        // No shell. NSIS requires an unquoted final /D, including for spaces.
        use std::os::windows::process::CommandExt;
        command
            .current_dir(&self.dir)
            .env("MF_MACHINE", if self.machine { "1" } else { "0" })
            .env("MF_OPERATION", op)
            .env("MF_OPTIONS", options)
            .env("MF_OLD", old)
            .env("MF_DISPLAY", version)
            .arg("/S")
            .raw_arg(format!("/D={}", path.display()));
        if op == "cleanup" {
            command.spawn()?;
            return Ok(());
        }
        let status = command.status()?;
        if !status.success() {
            return Err(Failure(
                1603,
                format!(
                    "NSIS could not {op} files or shortcuts. Check free space and folder access."
                ),
            ));
        }
        Ok(())
    }
}
impl Drop for Engine {
    fn drop(&mut self) {
        self.guard.take();
        let image = self.dir.join("engine.exe");
        if fs::remove_file(&image).is_err() && self.machine && image.exists() {
            // The asynchronous uninstaller cleanup may still be executing.
            // Defer only its private protected helper and empty directory.
            use windows::Win32::Storage::FileSystem::{MOVEFILE_DELAY_UNTIL_REBOOT, MoveFileExW};
            for path in [&image, &self.dir] {
                // SAFETY: paths are owned by this engine under Program Files.
                // A null destination requests deletion when the lock is gone.
                unsafe {
                    let _ = MoveFileExW(
                        &HSTRING::from(path.as_os_str()),
                        windows::core::PCWSTR::null(),
                        MOVEFILE_DELAY_UNTIL_REBOOT,
                    );
                }
            }
        } else {
            let _ = fs::remove_dir(&self.dir);
        }
    }
}

// The machine worker returns immediately after starting bounded cleanup.
pub fn retire(path: &Path, machine: bool) -> Result<()> {
    let previous = PathBuf::from(format!("{}.MinFrame-previous", path.display()));
    direct(&previous)?;
    Engine::open(machine)?.run("cleanup", &previous, "0000", "0000", VERSION)
}

fn check_files(p: &Plan) -> Result<()> {
    for name in ["minframe.exe", "libmpv-2.dll"] {
        let file = p.path.join(name);
        if file.try_exists()? {
            OpenOptions::new()
                .read(true)
                .write(true)
                .share_mode(0)
                .open(file)
                .map_err(|_| Failure(32, "Close any app using MinFrame files and retry.".into()))?;
        }
    }
    Ok(())
}

pub fn execute(
    p: &Plan,
    approved: platform::Approved,
    log: &mut File,
    report: &dyn Fn(u32, &'static str),
    cancel: &AtomicBool,
    ask: &dyn Fn(Question) -> Result<bool>,
) -> Result<bool> {
    let mut sessions = Vec::new();
    let result = (|| {
        if cancel.load(Ordering::Acquire) {
            return Err(Failure(1602, "Cancelled".into()));
        }
        platform::stop(approved, &mut sessions)?;
        if !p.machine {
            return apply(p, log, report, cancel, ask);
        }
        report(5, "Checking installation folder");
        if p.path != platform::program_files()?.join("MinFrame") {
            return Err(invalid("All-users setup requires Program Files."));
        }
        if !REMOVE {
            platform::check_shortcuts(p)?;
        }
        loop {
            if cancel.load(Ordering::Acquire) {
                return Err(Failure(1602, "Cancelled".into()));
            }
            report(90, "Installing for all users");
            match machine::elevate(&p.options) {
                Err(Failure(32, _)) if !p.silent => {
                    if !ask(Question::RetryFiles)? {
                        return Err(Failure(1602, "Cancelled".into()));
                    }
                }
                other => break other,
            }
        }
    })();
    // Keep playback in the original account, including after UAC refusal or
    // rollback. Never start a player from the privileged transaction worker.
    let mut failed = false;
    for session in &sessions {
        if session.reopen(&p.path).is_err() {
            failed = true;
        }
    }
    result?;
    if failed {
        return Err(Failure(
            1603,
            "MinFrame was installed but couldn't reopen your media.".into(),
        ));
    }
    Ok(!sessions.is_empty())
}

pub fn apply(
    p: &Plan,
    log: &mut dyn Write,
    report: &dyn Fn(u32, &'static str),
    cancel: &AtomicBool,
    ask: &dyn Fn(Question) -> Result<bool>,
) -> Result<()> {
    let path = &p.path;
    validate(path)?;
    direct(path)?;
    let root = path
        .ancestors()
        .last()
        .ok_or_else(|| invalid("Invalid drive."))?;
    // SAFETY: validated absolute drive root copied into a terminated string.
    if unsafe { GetDriveTypeW(&HSTRING::from(root.as_os_str())) } != 3 {
        return Err(invalid(
            "Install on a fixed local drive. Use the ZIP on removable drives.",
        ));
    }
    let upgrade = p.previous.is_some();
    if !REMOVE {
        platform::check_shortcuts(p)?;
    }
    if p.previous.as_ref().is_some_and(|old| old != path) {
        return Err(invalid(
            "Uninstall the existing copy before changing its location.",
        ));
    }
    let previous = PathBuf::from(format!("{}.MinFrame-previous", path.display()));
    let next = PathBuf::from(format!("{}.MinFrame-new", path.display()));
    direct(&previous)?;
    direct(&next)?;
    if upgrade && !path.try_exists()? && previous.try_exists()? {
        owned(&previous)?;
        fs::rename(&previous, path)?;
    }
    if previous.try_exists()? || next.try_exists()? {
        return Err(invalid(
            "A previous transaction remains. Inspect the MinFrame-new and MinFrame-previous folders before retrying.",
        ));
    }
    if upgrade {
        owned(path)?
    } else if path.try_exists()? {
        return Err(invalid("Choose a new, unused folder for MinFrame."));
    }
    let step = |value, text| -> Result<()> {
        report(value, text);
        if cancel.load(Ordering::Acquire) {
            return Err(Failure(1602, "Cancelled".into()));
        }
        Ok(())
    };
    step(5, "Checking installation folder")?;
    let engine = Engine::open(p.machine)?;
    if !REMOVE {
        fs::create_dir_all(
            path.parent()
                .ok_or_else(|| invalid("Missing parent directory."))?,
        )?;
        fs::create_dir(&next)?;
    }
    let result = (|| {
        if !REMOVE {
            step(15, "Unpacking the player and media library")?;
            writeln!(log, "extract {}", next.display())?;
            engine.run("extract", &next, "0000", "0000", VERSION)?;
            step(65, "Verifying extracted files")?;
            owned(&next)?;
            for (name, expected) in HASHES {
                if hash(&mut locked(&next.join(name))?)? != *expected {
                    return Err(invalid(
                        "File verification failed. Obtain a fresh installer.",
                    ));
                }
            }
        }
        if upgrade {
            // Keep the verified staging directory while the user releases a lock.
            // Never close a player that appeared after the initial consent.
            loop {
                step(80, "Checking access to app files")?;
                match check_files(p) {
                    Err(Failure(32, _)) if !p.silent => {
                        if !ask(Question::RetryFiles)? {
                            return Err(Failure(1602, "File retry declined.".into()));
                        }
                    }
                    result => break result?,
                }
            }
        }
        step(90, "Updating Windows shortcuts and settings")?;
        writeln!(log, "commit options={}", p.options)?;
        if upgrade {
            fs::rename(path, &previous)?
        }
        if !REMOVE && let Err(e) = fs::rename(&next, path) {
            if upgrade {
                fs::rename(&previous, path)?
            }
            return Err(e.into());
        }
        let result = if REMOVE {
            engine.run("remove", path, "0000", &p.old, VERSION)
        } else {
            engine.run("register", path, &p.options, &p.old, VERSION)
        };
        if let Err(e) = result {
            if !REMOVE {
                fs::rename(path, &next)?
            }
            if upgrade {
                fs::rename(&previous, path)?;
                engine.run("register", path, &p.old, &p.options, &p.version)?;
            } else {
                let _ = engine.run("remove", path, "0000", &p.options, VERSION);
            }
            return Err(e);
        }
        platform::refresh();
        if upgrade {
            clear(&previous, REMOVE)?;
        }
        report(100, "Complete");
        Ok(())
    })();
    if !REMOVE && next.try_exists()? {
        clear(&next, false)?;
    }
    result
}
