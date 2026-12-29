//! Native dialogs, user appearance store and OS accessibility preferences.
use super::{Playlist, Result, playlist};
use player_core::{Media, ui::*};
use std::{
    ffi::OsString,
    fs,
    io::{Read, Write},
    os::windows::ffi::OsStringExt,
    path::{Path, PathBuf},
};
use windows::{
    UI::ViewManagement::{UIColorType, UISettings},
    Win32::{
        Foundation::*,
        Graphics::Gdi::{
            COLOR_HIGHLIGHT, COLOR_HIGHLIGHTTEXT, COLOR_WINDOW, COLOR_WINDOWTEXT, GetSysColor,
        },
        Storage::FileSystem::*,
        System::Com::*,
        UI::{Accessibility::*, Controls::Dialogs::*, Shell::*, WindowsAndMessaging::*},
    },
    core::{HRESULT, HSTRING, w},
};

pub fn preferences(battery: bool, no_blur: bool) -> Policy {
    let settings = UISettings::new().ok();
    let get = |which| settings.as_ref()?.GetColorValue(which).ok();
    let accent = get(UIColorType::Accent).map(|c| u32::from_be_bytes([0, c.R, c.G, c.B]));
    let light = get(UIColorType::Background).is_some_and(|c| c.R > 127);
    let no_motion = settings
        .as_ref()
        .is_some_and(|s| !s.AnimationsEnabled().unwrap_or(true));
    let reduce = settings
        .as_ref()
        .is_some_and(|s| !s.AdvancedEffectsEnabled().unwrap_or(true));
    let mut hc = HIGHCONTRASTW {
        cbSize: size_of::<HIGHCONTRASTW>() as u32,
        ..Default::default()
    };
    // SAFETY: Windows writes to the matching sized structure. No settings are changed.
    unsafe {
        let _ = SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            hc.cbSize,
            Some(std::ptr::from_mut(&mut hc).cast()),
            Default::default(),
        );
    }
    let contrast = hc.dwFlags.contains(HCF_HIGHCONTRASTON);
    let system_colors = contrast.then(|| {
        [
            COLOR_WINDOW,
            COLOR_WINDOWTEXT,
            COLOR_HIGHLIGHT,
            COLOR_HIGHLIGHTTEXT,
        ]
        .map(|index| {
            // SAFETY: read-only system palette query returns a COLORREF in BGR order.
            unsafe { GetSysColor(index).swap_bytes() >> 8 }
        })
    });
    Policy {
        light,
        accent,
        contrast,
        system_colors,
        no_motion,
        reduce,
        battery,
        no_blur,
    }
}
pub fn choose_color(hwnd: HWND, initial: u32) -> Option<u32> {
    let mut colors = [COLORREF(0xffffff); 16];
    let flip = |v: u32| v.swap_bytes() >> 8;
    let mut dialog = CHOOSECOLORW {
        lStructSize: size_of::<CHOOSECOLORW>() as u32,
        hwndOwner: hwnd,
        rgbResult: COLORREF(flip(initial)),
        lpCustColors: colors.as_mut_ptr(),
        Flags: CC_FULLOPEN | CC_RGBINIT,
        ..Default::default()
    };
    // SAFETY: synchronous modal dialog, full custom color storage lives through return.
    unsafe {
        ChooseColorW(&mut dialog)
            .as_bool()
            .then(|| flip(dialog.rgbResult.0))
    }
}
pub fn alert(hwnd: HWND, s: &str) {
    // SAFETY: owner lives through modal dispatch. Message text is a temporary UTF-16 copy.
    unsafe {
        MessageBoxW(
            Some(hwnd),
            &HSTRING::from(s),
            w!("MinFrame"),
            MB_OK | MB_ICONWARNING,
        );
    }
}
#[derive(Clone, Copy, PartialEq)]
pub enum Purpose {
    Media,
    Folder,
    Subtitle,
    LoadKeys,
    SaveKeys,
    LoadPreset,
    SavePreset,
    Frame,
}
pub fn pick(hwnd: HWND, purpose: Purpose, base: Option<&Path>) -> Result<Option<PathBuf>> {
    let folder = purpose == Purpose::Folder;
    let preset = matches!(
        purpose,
        Purpose::LoadKeys | Purpose::SaveKeys | Purpose::LoadPreset | Purpose::SavePreset
    );
    let save = matches!(
        purpose,
        Purpose::Frame | Purpose::SaveKeys | Purpose::SavePreset
    );
    // SAFETY: shell dialogs run on the owner STA. Copy the path and free the shell allocation.
    unsafe {
        let d: IFileDialog = CoCreateInstance(
            if save {
                &FileSaveDialog
            } else {
                &FileOpenDialog
            },
            None,
            CLSCTX_INPROC_SERVER,
        )?;
        let mut flags =
            d.GetOptions()? | FOS_FORCEFILESYSTEM | FOS_NOCHANGEDIR | FOS_DONTADDTORECENT;
        if folder {
            flags |= FOS_PICKFOLDERS
        }
        if save {
            flags |= FOS_OVERWRITEPROMPT
        }
        d.SetOptions(flags)?;
        if preset {
            d.SetDefaultExtension(w!("toml"))?;
            if matches!(purpose, Purpose::LoadKeys | Purpose::SaveKeys) {
                d.SetTitle(w!("MinFrame shortcut preset (.toml)"))?
            } else {
                d.SetTitle(w!("MinFrame appearance preset (.toml)"))?
            }
        }
        if purpose == Purpose::Subtitle {
            d.SetTitle(w!("Load local subtitles"))?;
        }
        if purpose == Purpose::Frame {
            d.SetDefaultExtension(w!("png"))?;
            d.SetTitle(w!("Save video frame (.png)"))?
        }
        if let Some(dir) = base {
            let item: IShellItem =
                SHCreateItemFromParsingName(&HSTRING::from(dir.as_os_str()), None)?;
            d.SetFolder(&item)?;
        }
        if let Err(e) = d.Show(Some(hwnd)) {
            if e.code() == HRESULT::from_win32(ERROR_CANCELLED.0) {
                return Ok(None);
            }
            return Err(e.into());
        }
        let name = d.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?;
        let path = PathBuf::from(OsString::from_wide(name.as_wide()));
        CoTaskMemFree(Some(name.0.cast()));
        if path.to_string_lossy().starts_with(r"\\") {
            return Err("Choose a local drive".into());
        }
        if purpose == Purpose::Frame
            && path
                .extension()
                .is_none_or(|ext| !ext.eq_ignore_ascii_case("png"))
        {
            return Err("Choose a .png filename".into());
        }
        if preset
            && path
                .extension()
                .is_none_or(|s| !s.eq_ignore_ascii_case("toml"))
        {
            return Err("Choose a .toml file".into());
        }
        Ok(Some(path))
    }
}
pub fn media(paths: Vec<PathBuf>) -> Result<Playlist> {
    let mut files = vec![];
    let mut discover = paths.len() == 1;
    for path in paths {
        if path.to_string_lossy().starts_with(r"\\") {
            return Err("Choose a local drive".into());
        }
        if path.is_dir() {
            discover = false;
            let mut items = vec![];
            for entry in fs::read_dir(path)?.take(playlist::LIMIT).flatten() {
                let p = entry.path();
                if entry.file_type().is_ok_and(|t| t.is_file())
                    && (playlist::video(&p)
                        || p.extension().is_some_and(|e| {
                            matches!(
                                e.to_ascii_lowercase().to_str(),
                                Some("flac" | "wav" | "mp3" | "m4a" | "ogg" | "opus")
                            )
                        }))
                {
                    items.push(p)
                }
            }
            items.sort();
            for p in items {
                files.push(Media::open(p)?)
            }
        } else {
            files.push(Media::open(path)?)
        }
        if files.len() > playlist::LIMIT {
            return Err("Choose fewer than 4097 files".into());
        }
    }
    if files.is_empty() {
        return Err("No supported files found".into());
    }
    Ok(if discover {
        Playlist::discover(files)
    } else {
        Playlist::explicit(files)
    })
}
pub fn dropped(drop: HDROP) -> Result<Playlist> {
    let mut paths = vec![];
    // SAFETY: WM_DROPFILES transfers the drop handle. Copy paths before DragFinish.
    unsafe {
        for i in 0..DragQueryFileW(drop, u32::MAX, None).min(256) {
            let mut s = vec![0; DragQueryFileW(drop, i, None) as usize + 1];
            let count = DragQueryFileW(drop, i, Some(&mut s));
            if count > 0 {
                paths.push(PathBuf::from(OsString::from_wide(&s[..count as usize])))
            }
        }
        DragFinish(drop)
    }
    media(paths)
}
fn root() -> Result<PathBuf> {
    let dir = PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("Local app data unavailable")?);
    if !dir.is_absolute() {
        return Err("Invalid app data location".into());
    }
    Ok(dir.join("MinFrame"))
}
fn read(path: &Path) -> Result<Appearance> {
    let mut text = String::new();
    fs::File::open(path)?
        .take(32769)
        .read_to_string(&mut text)?;
    Ok(Appearance::decode(&text)?)
}
fn bounded(path: &Path, limit: u64) -> Result<String> {
    let mut data = String::new();
    fs::File::open(path)?
        .take(limit + 1)
        .read_to_string(&mut data)?;
    if data.len() as u64 > limit {
        return Err("Shortcut file too large".into());
    }
    Ok(data)
}
pub fn load_keys(a: &Appearance) -> Result<Shortcuts> {
    let path = root()?.join("shortcuts.toml");
    if path.try_exists()? {
        Ok(Shortcuts::decode(&bounded(&path, 524288)?)?)
    } else {
        let keys = Shortcuts::migrate(a);
        if keys.active() == "Custom" {
            save_keys(&keys)?
        }
        Ok(keys)
    }
}
pub fn save_keys(keys: &Shortcuts) -> Result<()> {
    write(&root()?.join("shortcuts.toml"), keys.encode()?)
}
pub fn transfer_keys(h: HWND, keys: &mut Shortcuts, import: bool) -> Result<bool> {
    let Some(path) = pick(
        h,
        if import {
            Purpose::LoadKeys
        } else {
            Purpose::SaveKeys
        },
        None,
    )?
    else {
        return Ok(false);
    };
    if import {
        keys.import(
            path.file_stem()
                .and_then(|v| v.to_str())
                .ok_or("Choose a valid preset filename")?,
            &bounded(&path, 65536)?,
        )?;
    } else {
        if path.parent() == Some(root()?.as_path()) {
            return Err("Export outside the preferences folder".into());
        }
        write(&path, keys.export()?)?
    }
    Ok(import)
}
pub fn load() -> Result<Appearance> {
    let p = root()?.join("appearance.toml");
    if p.try_exists()? {
        read(&p)
    } else {
        Ok(Appearance::fresh())
    }
}
fn write(path: &Path, text: String) -> Result<()> {
    let dir = path.parent().ok_or("Missing settings directory")?;
    fs::create_dir_all(dir)?;
    let tmp = dir.join(format!(".minframe-{}.tmp", std::process::id()));
    let mut file = fs::File::create_new(&tmp)?;
    let result = (|| -> Result<()> {
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        drop(file);
        // SAFETY: both paths are owned UTF-16 buffers, rename within the same directory.
        unsafe {
            MoveFileExW(
                &HSTRING::from(tmp.as_os_str()),
                &HSTRING::from(path.as_os_str()),
                MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
            )?
        }
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}
pub fn save(a: &Appearance) -> Result<()> {
    write(&root()?.join("appearance.toml"), a.encode()?)
}
pub fn presets() -> Vec<String> {
    let Ok(dir) = root().map(|p| p.join("Presets")) else {
        return vec![];
    };
    let Ok(entries) = fs::read_dir(dir) else {
        return vec![];
    };
    let mut names: Vec<_> = entries
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
        .filter_map(|e| {
            let p = e.path();
            if !p.extension()?.eq_ignore_ascii_case("toml") {
                return None;
            }
            Some(p.file_stem()?.to_str()?.to_owned())
        })
        .take(128)
        .collect();
    names.sort();
    names
}
pub fn preset(hwnd: HWND, u: &mut Ui, action: Action) -> Result<()> {
    let base = root()?.join("Presets");
    fs::create_dir_all(&base)?;
    let named = |i: usize| {
        u.presets
            .get(i)
            .map(|s| base.join(format!("{s}.toml")))
            .ok_or("Missing preset")
    };
    match action {
        Action::Save | Action::Rename(_) | Action::Export => {
            let local = action != Action::Export;
            let Some(path) = pick(hwnd, Purpose::SavePreset, local.then_some(&base))? else {
                return Ok(());
            };
            if local && path.parent() != Some(&base) {
                return Err("Use the Presets folder, or choose Export".into());
            }
            if let Action::Rename(i) = action {
                let old = named(i)?;
                if path.try_exists()? {
                    return Err("Choose an unused preset name".into());
                }
                fs::rename(old, path)?;
            } else {
                write(&path, u.a.encode()?)?
            }
        }
        Action::Import => {
            if let Some(p) = pick(hwnd, Purpose::LoadPreset, None)? {
                u.a = read(&p)?
            }
        }
        Action::Load(i) => u.a = read(&named(i)?)?,
        Action::Delete(i) => {
            let path = named(i)?;
            // SAFETY: the confirmation is scoped to the selected user preset only.
            if unsafe {
                MessageBoxW(
                    Some(hwnd),
                    w!("Delete this preset?"),
                    w!("MinFrame"),
                    MB_YESNO | MB_DEFBUTTON2,
                )
            } == IDYES
            {
                fs::remove_file(path)?
            }
        }
        _ => return Ok(()),
    }
    u.presets = presets();
    Ok(())
}

/// Store only a normal window rectangle. Revalidate dimensions and monitor work area on restore.
pub fn store_placement(r: RECT) -> Result<()> {
    write(
        &root()?.join("placement.txt"),
        format!(
            "{} {} {} {}",
            r.left,
            r.top,
            r.right - r.left,
            r.bottom - r.top
        ),
    )
}
pub fn placement() -> Option<[i32; 4]> {
    let mut text = String::new();
    fs::File::open(root().ok()?.join("placement.txt"))
        .ok()?
        .take(128)
        .read_to_string(&mut text)
        .ok()?;
    let rect: [i32; 4] = text
        .split_whitespace()
        .map(str::parse)
        .collect::<std::result::Result<Vec<_>, _>>()
        .ok()?
        .try_into()
        .ok()?;
    ((380..=16384).contains(&rect[2]) && (260..=16384).contains(&rect[3])).then_some(rect)
}
