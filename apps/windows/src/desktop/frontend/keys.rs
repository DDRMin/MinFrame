//! Convert a single queued message. Never cache pressed keys across focus/layout changes.
use super::*;

pub(super) fn key_name(v: usize, flags: isize) -> Option<&'static str> {
    let extended = flags & (1 << 24) != 0;
    // NumLock-off navigation uses the same virtual keys, without E0. A missing
    // scan code denotes synthetic input with no physical keypad information.
    if !extended && flags & 0xff0000 != 0 {
        match v {
            0x0c => return Some("Num5"),
            0x21..=0x28 => {
                return Some(
                    [
                        "Num9", "Num3", "Num1", "Num7", "Num4", "Num8", "Num6", "Num2",
                    ][v - 0x21],
                );
            }
            0x2d => return Some("Num0"),
            0x2e => return Some("NumDecimal"),
            _ => (),
        }
    }
    Some(match v {
        8 => "Backspace",
        9 => "Tab",
        13 if extended => "NumEnter",
        13 => "Enter",
        27 => "Escape",
        19 => "Pause",
        20 => "CapsLock",
        32 => "Space",
        0x21..=0x28 => [
            "PageUp", "PageDown", "End", "Home", "Left", "Up", "Right", "Down",
        ][v - 0x21],
        0x2d => "Insert",
        0x2e => "Delete",
        0x30..=0x39 => ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"][v - 0x30],
        0x41..=0x5a => [
            "A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M", "N", "O", "P", "Q",
            "R", "S", "T", "U", "V", "W", "X", "Y", "Z",
        ][v - 0x41],
        0x5d => "Menu",
        0x60..=0x69 => [
            "Num0", "Num1", "Num2", "Num3", "Num4", "Num5", "Num6", "Num7", "Num8", "Num9",
        ][v - 0x60],
        0x6a => "NumMultiply",
        0x6b => "NumAdd",
        0x6d => "NumSubtract",
        0x6e => "NumDecimal",
        0x6f => "NumDivide",
        0x70..=0x87 => [
            "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "F12", "F13",
            "F14", "F15", "F16", "F17", "F18", "F19", "F20", "F21", "F22", "F23", "F24",
        ][v - 0x70],
        0x90 => "NumLock",
        0x91 => "ScrollLock",
        0xb0..=0xb3 => ["MediaNext", "MediaPrevious", "MediaStop", "MediaPlay"][v - 0xb0],
        0xba..=0xc0 => [
            "Semicolon",
            "Equal",
            "Comma",
            "Minus",
            "Period",
            "Slash",
            "Grave",
        ][v - 0xba],
        0xdb..=0xde => ["LeftBracket", "Backslash", "RightBracket", "Quote"][v - 0xdb],
        0xe2 => "Oem102",
        _ => return None,
    })
}
pub(super) fn modifiers() -> Option<u8> {
    // SAFETY: read queue-relative state for this event only, including synthetic Ctrl on AltGr.
    let down = |v: VIRTUAL_KEY| unsafe { GetKeyState(v.0.into()) < 0 };
    if down(VK_RMENU) && down(VK_CONTROL) {
        return None;
    }
    Some(
        (u8::from(down(VK_CONTROL)) * CTRL)
            | (u8::from(down(VK_SHIFT)) * SHIFT)
            | (u8::from(down(VK_MENU)) * ALT)
            | (u8::from(down(VK_LWIN) || down(VK_RWIN)) * WIN),
    )
}
pub(super) fn mouse(msg: &MSG, bar: bool) -> Option<Chord> {
    let key = match msg.message {
        WM_LBUTTONDOWN => "LeftClick",
        WM_LBUTTONDBLCLK => "DoubleClick",
        WM_RBUTTONUP => "RightClick",
        WM_MBUTTONUP => "MiddleClick",
        WM_XBUTTONUP => {
            if msg.wParam.0 >> 16 == 1 {
                "X1"
            } else {
                "X2"
            }
        }
        WM_MOUSEWHEEL => {
            if (msg.wParam.0 >> 16) as i16 > 0 {
                "WheelUp"
            } else {
                "WheelDown"
            }
        }
        _ => return None,
    };
    Some(Chord {
        key,
        mods: modifiers()?,
        bar,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn translate() {
        assert_eq!(key_name(13, 1 << 24), Some("NumEnter"));
        assert_eq!(key_name(13, 0), Some("Enter"));
        assert_eq!(key_name(37, 0x4b0000), Some("Num4"));
        assert_eq!(key_name(37, 0x14b0000), Some("Left"));
        assert_eq!(key_name(17, 0), None);
        for v in 0..256 {
            if let Some(k) = key_name(v, 0)
                && !matches!(k, "F9" | "Escape")
            {
                assert!(Chord::parse(k).is_ok(), "{k}")
            }
        }
    }
}
