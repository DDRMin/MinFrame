//! One-shot local handoff. No media strings are passed through window messages.
use windows::{
    Win32::{Foundation::*, System::Memory::*, UI::WindowsAndMessaging::WM_APP},
    core::HSTRING,
};

pub const PROBE: u32 = WM_APP + 0x531;
pub const SAVE_AND_QUIT: u32 = PROBE + 1;
pub const READY: usize = 0x4d460001;
pub const SIZE: usize = 128 * 1024;

pub fn name(token: u128) -> HSTRING {
    HSTRING::from(format!(r"Local\MinFrame.Update.{token:032x}"))
}

/// Map only the fixed protocol length. The caller owns the handle. Copy to or
/// from private memory, never borrow data from another process. The controller
/// reads only after the player process has signalled exit.
pub fn transfer(handle: HANDLE, buffer: &mut [u8; SIZE], write: bool) -> std::io::Result<()> {
    let access = if write { FILE_MAP_WRITE } else { FILE_MAP_READ };
    // SAFETY: MapViewOfFile requires the full range to exist. The private buffer
    // is disjoint and has exactly SIZE bytes. No view escapes this function.
    unsafe {
        let view = MapViewOfFile(handle, access, 0, 0, SIZE);
        if view.Value.is_null() {
            return Err(std::io::Error::last_os_error());
        }
        let mapped = view.Value.cast::<u8>();
        if write {
            std::ptr::copy_nonoverlapping(buffer.as_ptr(), mapped, SIZE);
        } else {
            std::ptr::copy_nonoverlapping(mapped, buffer.as_mut_ptr(), SIZE);
        }
        UnmapViewOfFile(view)?;
    }
    Ok(())
}

pub fn position(text: &str) -> Option<(f64, bool)> {
    let (state, time) = text.split_once(':')?;
    let paused = match state {
        "paused" => true,
        "playing" => false,
        _ => return None,
    };
    let time: f64 = time.parse().ok()?;
    (time.is_finite() && time >= 0.).then_some((time, paused))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transport_state_is_bounded() {
        assert_eq!(position("paused:12.375"), Some((12.375, true)));
        assert_eq!(position("playing:0"), Some((0., false)));
        for text in [
            "paused:NaN",
            "playing:inf",
            "playing:-1",
            "cmd:1",
            "playing:1:1",
        ] {
            assert_eq!(position(text), None);
        }
    }
}
