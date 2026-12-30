//! Resolve once before any UI state is read. Never mix two stores in a session.
use std::{
    env, fs, io,
    os::windows::fs::MetadataExt,
    path::{Path, PathBuf},
    sync::OnceLock,
};
use windows::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;

static ROOT: OnceLock<PathBuf> = OnceLock::new();

pub fn initialize() -> Result<(), String> {
    let exe = env::current_exe().map_err(|e| e.to_string())?;
    let dir = exe.parent().ok_or("Missing application folder")?;
    let path = resolve(dir, env::var_os("LOCALAPPDATA").map(PathBuf::from))
        .map_err(|e| format!("Cannot open MinFrame settings. For portable use, extract the whole ZIP to a writable local folder. {e}"))?;
    ROOT.set(path)
        .map_err(|_| "Settings already initialized".into())
}

pub fn root() -> Result<&'static Path, String> {
    ROOT.get()
        .map(PathBuf::as_path)
        .ok_or_else(|| "Settings unavailable".into())
}

fn direct(path: &Path) -> io::Result<fs::Metadata> {
    let info = path.symlink_metadata()?;
    if info.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT.0 != 0 {
        return Err(io::Error::other("Linked portable storage is unsafe"));
    }
    Ok(info)
}

fn resolve(dir: &Path, local: Option<PathBuf>) -> io::Result<PathBuf> {
    match direct(&dir.join("MinFrame.portable")) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            return local
                .filter(|p| p.is_absolute())
                .map(|p| p.join("MinFrame"))
                .ok_or_else(|| io::Error::other("Invalid LocalAppData path"));
        }
        Err(e) => return Err(e),
        Ok(info) if !info.is_file() => return Err(io::Error::other("Invalid portable marker")),
        _ => {}
    }
    let data = dir.join("Data");
    fs::create_dir_all(&data)?;
    direct(&data)?;
    let probe = data.join(format!(".write-test-{}", std::process::id()));
    drop(fs::File::create_new(&probe)?);
    fs::remove_file(probe)?;
    Ok(data)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn portable_is_local_or_fails() -> io::Result<()> {
        let dir = env::temp_dir().join(format!("MinFrame 演示 {}", std::process::id()));
        fs::create_dir(&dir)?;
        let local = Some(dir.join("profile"));
        assert_eq!(resolve(&dir, local.clone())?, dir.join("profile/MinFrame"));
        fs::File::create_new(dir.join("MinFrame.portable"))?;
        let data = resolve(&dir, None)?;
        assert_eq!(data, dir.join("Data"));
        fs::remove_dir(&data)?;
        fs::File::create_new(&data)?;
        assert!(resolve(&dir, local).is_err());
        fs::remove_file(data)?;
        fs::remove_file(dir.join("MinFrame.portable"))?;
        fs::remove_dir(dir)
    }
}
