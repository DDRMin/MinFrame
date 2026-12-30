//! GDI owner drawing for native buttons, with the system backdrop around the card.
use super::*;
use windows::Win32::UI::Accessibility::*;

pub(super) fn theme(h: HWND) -> isize {
    let settings = UISettings::new().ok();
    let dark = settings
        .as_ref()
        .and_then(|s| s.GetColorValue(UIColorType::Background).ok())
        .is_none_or(|c| c.R < 128);
    let mut hc = HIGHCONTRASTW {
        cbSize: size_of::<HIGHCONTRASTW>() as u32,
        ..Default::default()
    };
    // SAFETY: sized input/output structures live through synchronous policy queries.
    unsafe {
        let _ = SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            hc.cbSize,
            Some(std::ptr::from_mut(&mut hc).cast()),
            Default::default(),
        );
        if hc.dwFlags.contains(HCF_HIGHCONTRASTON) {
            return CONTRAST;
        }
        let attr =
            |key, value: i32| DwmSetWindowAttribute(h, key, std::ptr::from_ref(&value).cast(), 4);
        let _ = attr(DWMWA_USE_IMMERSIVE_DARK_MODE, dark as i32);
        let mut state = if dark { DARK } else { 0 };
        if settings.is_some_and(|s| s.AdvancedEffectsEnabled().unwrap_or(false))
            && attr(DWMWA_SYSTEMBACKDROP_TYPE, DWMSBT_TRANSIENTWINDOW.0).is_ok()
            && DwmExtendFrameIntoClientArea(
                h,
                &MARGINS {
                    cxLeftWidth: scale(h, 12),
                    cxRightWidth: scale(h, 12),
                    cyTopHeight: scale(h, 12),
                    cyBottomHeight: scale(h, 12),
                },
            )
            .is_ok()
        {
            state |= GLASS;
        }
        state
    }
}
fn palette(state: isize) -> [COLORREF; 6] {
    if state & CONTRAST != 0 {
        return [
            COLOR_WINDOW,
            COLOR_WINDOW,
            COLOR_WINDOWTEXT,
            COLOR_WINDOWTEXT,
            COLOR_HIGHLIGHT,
            COLOR_HIGHLIGHTTEXT,
        ]
        .map(|c| {
            // SAFETY: scalar read-only system color lookup.
            COLORREF(unsafe { GetSysColor(c) })
        });
    }
    let colors: [u32; 6] = if state & DARK != 0 {
        [0x131f2e, 0x213346, 0xf5f8ff, 0xb6c8dc, 0x6bc6ff, 0x0d1016]
    } else {
        [0xf8fafd, 0xe7edf4, 0x132335, 0x43576a, 0x006a60, 0xffffff]
    };
    colors.map(|n| COLORREF(n.swap_bytes() >> 8))
}
pub(super) fn font(size: i32, weight: i32) -> HFONT {
    // SAFETY: caller owns returned GDI font. Negative height selects character size.
    unsafe {
        CreateFontW(
            -size,
            0,
            0,
            0,
            weight,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            CLEARTYPE_QUALITY,
            0,
            w!("Segoe UI Variable"),
        )
    }
}
fn rounded(dc: HDC, r: RECT, radius: i32, color: COLORREF) {
    // SAFETY: use borrowed stock objects and restore both previous selections.
    unsafe {
        let pen = SelectObject(dc, GetStockObject(NULL_PEN));
        let brush = SelectObject(dc, GetStockObject(DC_BRUSH));
        SetDCBrushColor(dc, color);
        let _ = RoundRect(dc, r.left, r.top, r.right, r.bottom, radius * 2, radius * 2);
        SelectObject(dc, brush);
        SelectObject(dc, pen);
    }
}
fn text(dc: HDC, mut r: RECT, value: &str, size: i32, weight: i32, color: COLORREF, center: bool) {
    let mut data: Vec<_> = value.encode_utf16().collect();
    // SAFETY: bounded UTF-16 slice. Deselect the owned font before deletion.
    unsafe {
        let f = font(size, weight);
        let prev = SelectObject(dc, f.into());
        SetBkMode(dc, TRANSPARENT);
        SetTextColor(dc, color);
        DrawTextW(
            dc,
            &mut data,
            &mut r,
            DT_SINGLELINE
                | DT_VCENTER
                | DT_END_ELLIPSIS
                | DT_NOPREFIX
                | if center { DT_CENTER } else { DT_LEFT },
        );
        SelectObject(dc, prev);
        let _ = DeleteObject(f.into());
    }
}
pub(super) fn control(h: HWND, dc: HDC, edit: bool) -> LRESULT {
    // SAFETY: WM_CTLCOLOR supplies a borrowed DC, return a stock brush.
    unsafe {
        let c = palette(GetWindowLongPtrW(h, GWLP_USERDATA));
        SetTextColor(dc, c[2]);
        SetBkColor(dc, c[edit as usize]);
        SetDCBrushColor(dc, c[edit as usize]);
        LRESULT(GetStockObject(DC_BRUSH).0 as isize)
    }
}
pub(super) fn button(h: HWND, d: &DRAWITEMSTRUCT) {
    let s = |n| scale(h, n);
    // SAFETY: the WM_DRAWITEM DC and control live for the duration of the callback.
    unsafe {
        let [base, panel, ink, _, accent, on] = palette(GetWindowLongPtrW(h, GWLP_USERDATA));
        let primary = d.CtlID == START as u32;
        let dc = d.hDC;
        let mut r = d.rcItem;
        SetDCBrushColor(dc, base);
        FillRect(dc, &r, HBRUSH(GetStockObject(DC_BRUSH).0));
        if d.itemState.0 & ODS_SELECTED.0 != 0 {
            let _ = InflateRect(&mut r, -s(2), -s(2));
        }
        rounded(dc, r, s(13), if primary { accent } else { panel });
        text(
            dc,
            r,
            &label(d.hwndItem),
            s(14),
            if primary { 600 } else { 400 },
            if primary { on } else { ink },
            true,
        );
        if d.itemState.0 & ODS_FOCUS.0 != 0 && d.itemState.0 & ODS_NOFOCUSRECT.0 == 0 {
            let _ = InflateRect(&mut r, -s(4), -s(4));
            let pen = CreatePen(PS_SOLID, s(1), if primary { on } else { accent });
            let old = SelectObject(dc, pen.into());
            let brush = SelectObject(dc, GetStockObject(NULL_BRUSH));
            let _ = RoundRect(dc, r.left, r.top, r.right, r.bottom, s(19), s(19));
            SelectObject(dc, brush);
            SelectObject(dc, old);
            let _ = DeleteObject(pen.into());
        }
    }
}
pub(super) fn window(h: HWND) {
    let s = |n| scale(h, n);
    let rect = |x, y, w, b| RECT {
        left: s(x),
        top: s(y),
        right: s(x + w),
        bottom: s(y + b),
    };
    // SAFETY: each paint pairs Begin/EndPaint. The shared icon is module-owned.
    unsafe {
        let state = GetWindowLongPtrW(h, GWLP_USERDATA);
        let progress = (state & 255) as i32;
        let [base, panel, ink, muted, accent, _] = palette(state);
        let mut ps = PAINTSTRUCT::default();
        let dc = BeginPaint(h, &mut ps);
        let mut bounds = RECT::default();
        let _ = GetClientRect(h, &mut bounds);
        SetDCBrushColor(
            dc,
            if state & GLASS != 0 {
                COLORREF(0)
            } else {
                base
            },
        );
        FillRect(dc, &bounds, HBRUSH(GetStockObject(DC_BRUSH).0));
        let _ = InflateRect(&mut bounds, -s(12), -s(12));
        rounded(dc, bounds, s(22), base);
        if let Ok(icon) = LoadImageW(
            GetModuleHandleW(None).ok().map(|m| HINSTANCE(m.0)),
            PCWSTR(std::ptr::without_provenance(1)),
            IMAGE_ICON,
            s(68),
            s(68),
            LR_SHARED,
        ) {
            let _ = DrawIconEx(
                dc,
                s(27),
                s(25),
                HICON(icon.0),
                s(68),
                s(68),
                0,
                None,
                DI_NORMAL,
            );
        }
        text(
            dc,
            rect(106, 30, 220, 36),
            "MinFrame",
            s(26),
            600,
            ink,
            false,
        );
        text(
            dc,
            rect(360, 34, 115, 26),
            &format!("v{VERSION}"),
            s(13),
            500,
            muted,
            true,
        );
        text(
            dc,
            rect(107, 66, 375, 23),
            "A native video and audio player for Windows 11",
            s(14),
            400,
            muted,
            false,
        );
        if progress == 0 && !REMOVE {
            text(
                dc,
                rect(33, 115, 440, 26),
                "Install for this account",
                s(14),
                600,
                ink,
                false,
            );
            rounded(dc, rect(32, 146, 448, 42), s(11), panel);
            text(
                dc,
                rect(195, 195, 282, 33),
                "Includes a Start menu shortcut",
                s(13),
                400,
                muted,
                true,
            );
        } else {
            let status = match progress {
                0 => "Uninstall MinFrame and keep your settings?",
                1..=5 => "Checking installation folder",
                6..=15 => "Unpacking the player and media library",
                16..=65 => "Verifying extracted files",
                66..=80 => "Checking for running players",
                81..=99 => "Updating Windows shortcuts and settings",
                _ if REMOVE => "MinFrame removed. Your settings are saved.",
                _ => "MinFrame is ready.",
            };
            text(dc, rect(34, 117, 446, 32), status, s(17), 600, ink, false);
            if progress > 0 {
                rounded(dc, rect(34, 161, 444, 6), s(3), panel);
                let amount = if progress == 100 {
                    100
                } else {
                    (state >> 16) as i32
                };
                rounded(dc, rect(34, 161, 444 * amount / 100, 6), s(3), accent);
            }
        }
        let _ = EndPaint(h, &ps);
    }
}
