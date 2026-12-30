//! DPI-independent setup artwork. Win32 still owns input, focus and accessibility.
use super::*;
use windows::Win32::UI::{
    Accessibility::*,
    Shell::{DefSubclassProc, SetWindowSubclass},
};
mod canvas;
use canvas::*;

pub(super) fn motion(state: isize) -> bool {
    state & CONTRAST == 0 && UISettings::new().is_ok_and(|s| s.AnimationsEnabled().unwrap_or(false))
}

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
    // SAFETY: sized inputs are borrowed for each synchronous policy query.
    unsafe {
        let _ = SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            hc.cbSize,
            Some(std::ptr::from_mut(&mut hc).cast()),
            Default::default(),
        );
        let high = hc.dwFlags.contains(HCF_HIGHCONTRASTON);
        let state = if high {
            CONTRAST
        } else if dark {
            DARK
        } else {
            0
        };
        let attr =
            |key, value: i32| DwmSetWindowAttribute(h, key, std::ptr::from_ref(&value).cast(), 4);
        let _ = attr(DWMWA_USE_IMMERSIVE_DARK_MODE, (dark && !high) as i32);
        // DWM owns the outer corners. Extending glass under opaque client paint
        // leaves black wedges on some Windows builds and during PrintWindow.
        let glass = !high && settings.is_some_and(|s| s.AdvancedEffectsEnabled().unwrap_or(false));
        let _ = attr(
            DWMWA_SYSTEMBACKDROP_TYPE,
            if glass {
                DWMSBT_MAINWINDOW
            } else {
                DWMSBT_NONE
            }
            .0,
        );
        let _ = attr(
            DWMWA_CAPTION_COLOR,
            if high || glass {
                -1
            } else {
                bgr(palette(state).base).0 as i32
            },
        );
        state
    }
}

struct Icon(HICON);
impl Icon {
    fn load(side: i32) -> Result<Self> {
        // SAFETY: private resource 1 in our executable. Drop owns this handle.
        unsafe {
            let instance = HINSTANCE(GetModuleHandleW(None)?.0);
            let handle = LoadImageW(
                Some(instance),
                PCWSTR(std::ptr::without_provenance(1)),
                IMAGE_ICON,
                side,
                side,
                LR_DEFAULTCOLOR,
            )?;
            Ok(Self(HICON(handle.0)))
        }
    }
}
impl Drop for Icon {
    fn drop(&mut self) {
        // SAFETY: the private icon is no longer used by the window.
        unsafe {
            let _ = DestroyIcon(self.0);
        }
    }
}

pub(super) struct Icons([Icon; 2]);
impl Icons {
    pub(super) fn load(h: HWND) -> Result<Self> {
        // SAFETY: synchronous sends replace both icons before releasing the old pair.
        unsafe {
            let dpi = GetDpiForWindow(h);
            let icons = Self([
                Icon::load(GetSystemMetricsForDpi(SM_CXICON, dpi))?,
                Icon::load(GetSystemMetricsForDpi(SM_CXSMICON, dpi))?,
            ]);
            for (kind, icon) in [ICON_BIG, ICON_SMALL].into_iter().zip(&icons.0) {
                SendMessageW(
                    h,
                    WM_SETICON,
                    Some(WPARAM(kind as usize)),
                    Some(LPARAM(icon.0.0 as isize)),
                );
            }
            Ok(icons)
        }
    }
}

pub(super) fn initialize(h: HWND, content: Option<prompt::Content>) -> Result<()> {
    Ok(canvas::attach(h, content)?)
}
pub(super) fn release(h: HWND) {
    canvas::detach(h);
}

pub(super) fn font(size: i32, weight: i32) -> HFONT {
    // SAFETY: the native edit borrows this font until replacement or destruction.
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
            w!("Segoe UI"),
        )
    }
}

pub(super) fn control(h: HWND, dc: HDC, edit: bool) -> LRESULT {
    // SAFETY: WM_CTLCOLOR supplies a borrowed DC. Return a stock brush.
    unsafe {
        let c = palette(GetWindowLongPtrW(h, GWLP_USERDATA));
        let bg = bgr(if edit { c.field } else { c.base });
        SetTextColor(dc, bgr(c.ink));
        SetBkColor(dc, bg);
        SetDCBrushColor(dc, bg);
        LRESULT(GetStockObject(DC_BRUSH).0 as isize)
    }
}

pub(super) fn button(h: HWND, d: &DRAWITEMSTRUCT) {
    let id = d.CtlID as i32;
    let title = label(d.hwndItem);
    let focus = d.itemState.0 & ODS_FOCUS.0 != 0 && d.itemState.0 & ODS_NOFOCUSRECT.0 == 0;
    let pressed = d.itemState.0 & ODS_SELECTED.0 != 0;
    // SAFETY: this scalar is owned by our button subclass.
    let hover = unsafe { GetWindowLongPtrW(d.hwndItem, GWLP_USERDATA) != 0 };
    draw(h, d.hDC, d.rcItem, |a, c, w, b| {
        let link = id == LICENSE || id == ADVANCED;
        let primary = id == START;
        let bg = if id == ADVANCED { c.base } else { c.footer };
        a.clear(bg);
        let box_rect = area(2., 2., w - 4., b - 4.);
        if !link || pressed || hover {
            let fill = if primary { c.accent } else { c.field };
            a.panel(box_rect, 6., fill);
            if !primary {
                a.stroke(box_rect, 6., c.edge, 0.8);
            }
            if pressed || hover {
                a.tint(
                    box_rect,
                    6.,
                    if primary { c.on } else { c.ink },
                    if pressed { 0.13 } else { 0.06 },
                );
            }
        }
        let color = if primary {
            c.on
        } else if link {
            c.link
        } else {
            c.ink
        };
        let y = if pressed { 1. } else { 0. };
        if id == ADVANCED {
            a.chevron(14., b / 2., c.link, title.starts_with("Fewer"));
            a.text(&title, area(28., y, w - 30., b), 13., color, true, false)?;
        } else {
            a.text(
                &title,
                area(0., y, w, b),
                if link { 13. } else { 14. },
                color,
                primary,
                true,
            )?;
        }
        if focus {
            a.stroke(area(0.8, 0.8, w - 1.6, b - 1.6), 7.5, c.ink, 0.65);
        }
        Ok(())
    });
}

pub(super) fn track_button(h: HWND) -> Result<()> {
    // SAFETY: no cross-thread callback or borrowed user data.
    unsafe {
        SetWindowSubclass(h, Some(button_proc), 1, 0).ok()?;
    }
    Ok(())
}

unsafe extern "system" fn button_proc(
    h: HWND,
    msg: u32,
    w: WPARAM,
    l: LPARAM,
    _: usize,
    _: usize,
) -> LRESULT {
    // SAFETY: the owner-drawn button's user slot stores just its hover bit.
    // Only invalidate at entry and exit, with no polling or capture.
    unsafe {
        if msg == WM_MOUSEMOVE && GetWindowLongPtrW(h, GWLP_USERDATA) == 0 {
            let mut event = TRACKMOUSEEVENT {
                cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: TME_LEAVE,
                hwndTrack: h,
                ..Default::default()
            };
            if TrackMouseEvent(&mut event).is_ok() {
                SetWindowLongPtrW(h, GWLP_USERDATA, 1);
                let _ = InvalidateRect(Some(h), None, false);
            }
        } else if msg == WM_MOUSELEAVE || (msg == WM_SHOWWINDOW && w.0 == 0) {
            SetWindowLongPtrW(h, GWLP_USERDATA, 0);
            let _ = InvalidateRect(Some(h), None, false);
        }
        DefSubclassProc(h, msg, w, l)
    }
}

pub(super) fn style_checkbox(h: HWND) -> Result<()> {
    // SAFETY: the subclass carries no pointers and lives on the owner thread.
    unsafe {
        SetWindowSubclass(h, Some(check_proc), 1, 0).ok()?;
    }
    Ok(())
}

unsafe extern "system" fn check_proc(
    h: HWND,
    msg: u32,
    w: WPARAM,
    l: LPARAM,
    _: usize,
    _: usize,
) -> LRESULT {
    // SAFETY: retain the standard checkbox behavior and state. Each DC is
    // borrowed from Windows for this message only.
    unsafe {
        match msg {
            WM_ERASEBKGND => return LRESULT(1),
            WM_PRINTCLIENT | WM_PAINT => {
                let Ok(parent) = GetParent(h) else {
                    return DefSubclassProc(h, msg, w, l);
                };
                let mut ps = PAINTSTRUCT::default();
                let dc = if msg == WM_PAINT {
                    BeginPaint(h, &mut ps)
                } else {
                    HDC(w.0 as *mut _)
                };
                let mut rect = RECT::default();
                let _ = GetClientRect(h, &mut rect);
                let name = label(h);
                let checked = SendMessageW(h, BM_GETCHECK, None, None).0 == 1;
                let focus =
                    GetFocus() == h && SendMessageW(h, WM_QUERYUISTATE, None, None).0 & 1 == 0;
                let id = GetDlgCtrlID(h);
                let launch = id == LAUNCH;
                let radio = matches!(id, CURRENT | EVERYONE);
                // Child DCs have a local origin. Sample the same parent-space
                // gradient as the header so the option row has no opaque seam.
                let mut origin = POINT::default();
                let mut client = RECT::default();
                let dpi = GetDpiForWindow(parent) as f32 / 96.;
                if radio {
                    MapWindowPoints(Some(h), Some(parent), std::slice::from_mut(&mut origin));
                    let _ = GetClientRect(parent, &mut client);
                }
                let glow = radio && GetWindowLongPtrW(parent, GWLP_USERDATA) & CONTRAST == 0;
                draw(parent, dc, rect, |a, c, width, height| {
                    a.clear(if launch { c.footer } else { c.base });
                    if glow {
                        a.sky(
                            client.right as f32 / dpi,
                            c.glow,
                            origin.x as f32 / dpi,
                            origin.y as f32 / dpi,
                        )?;
                    }
                    let cy = height / 2.;
                    let square = area(3., cy - 8., 16., 16.);
                    if radio {
                        a.stroke(square, 8., if checked { c.accent } else { c.muted }, 1.5);
                        if checked {
                            a.panel(area(7., cy - 4., 8., 8.), 4., c.accent);
                        }
                    } else if checked {
                        a.panel(square, 4., c.accent);
                        a.check(11., cy, c.on);
                    } else {
                        a.stroke(square, 4., c.muted, 1.1);
                    }

                    a.text(
                        &name,
                        area(28., 0., width - 28., height),
                        13.5,
                        if focus { c.link } else { c.ink },
                        focus,
                        false,
                    )
                });
                if msg == WM_PAINT {
                    let _ = EndPaint(h, &ps);
                }
                return LRESULT(0);
            }
            _ => {}
        }
        let result = DefSubclassProc(h, msg, w, l);
        if matches!(
            msg,
            WM_SETFOCUS | WM_KILLFOCUS | BM_SETCHECK | BM_SETSTATE | WM_UPDATEUISTATE
        ) {
            let _ = InvalidateRect(Some(h), None, false);
        }
        result
    }
}

fn heading(progress: i32, action: &str) -> (String, String) {
    if progress == 100 {
        if REMOVE {
            (
                "MinFrame removed".into(),
                "Your settings and presets have been kept.".into(),
            )
        } else {
            ("MinFrame is ready".into(), "Installation complete.".into())
        }
    } else if progress > 0 {
        let title = match action {
            "Repair" => "Repairing MinFrame",
            "Update" => "Updating MinFrame",
            "Uninstall" => "Removing MinFrame",
            _ => "Installing MinFrame",
        };
        let status = match progress {
            1 => "Preparing setup",
            2..=5 => "Checking the installation folder",
            6..=15 => "Unpacking the player and media library",
            16..=65 => "Verifying the extracted files",
            66..=80 => "Checking access to the app files",
            _ if REMOVE => "Removing files and shortcuts",
            _ => "Updating shortcuts and settings",
        };
        (title.into(), status.into())
    } else if REMOVE {
        (
            "Uninstall MinFrame?".into(),
            "Your settings and presets will be kept.".into(),
        )
    } else {
        (
            format!("{action} MinFrame"),
            format!("Media player for Windows 11   ·   v{VERSION}"),
        )
    }
}

pub(super) fn window(h: HWND) {
    // SAFETY: one synchronous paint on the owner thread. The icon is owned
    // only for the blit and always released after DrawIconEx.
    unsafe {
        let state = GetWindowLongPtrW(h, GWLP_USERDATA);
        let progress = (state & 255) as i32;
        let (title, mut subtitle) = heading(progress, &label(child(h, START)));
        if state & RESUMED != 0 {
            subtitle = "Reopening your media at the saved position.".into();
        } else if state & MACHINE != 0 && (90..100).contains(&progress) {
            subtitle = "Applying changes for all users".into();
        }
        let mut ps = PAINTSTRUCT::default();
        let dc = BeginPaint(h, &mut ps);
        let mut rect = RECT::default();
        let _ = GetClientRect(h, &mut rect);
        let entry = GetFocus() == child(h, PATH);
        draw(h, dc, rect, |a, c, w, b| {
            let footer = b - FOOTER as f32;
            a.clear(c.base);
            if state & CONTRAST == 0 {
                a.sky(w, c.glow, 0., 0.)?;
                if a.prompt.is_none() {
                    a.wave(w - 70., 55., c.link);
                }
            }
            a.panel(area(0., footer, w, b - footer), 0., c.footer);
            a.panel(area(0., footer, w, 0.65), 0., c.edge);
            if let Some(info) = &a.prompt {
                a.text(
                    info.title,
                    area(108., 22., w - 128., 34.),
                    21.,
                    c.ink,
                    true,
                    false,
                )?;
                a.text(
                    &info.subtitle,
                    area(109., 56., w - 128., 24.),
                    13.5,
                    c.link,
                    true,
                    false,
                )?;
                return a.text(
                    info.detail,
                    area(28., 99., w - 56., 26.),
                    14.,
                    c.ink,
                    false,
                    false,
                );
            }
            a.text(
                &title,
                area(108., 23., w - 125., 35.),
                23.,
                c.ink,
                true,
                false,
            )?;
            a.text(
                &subtitle,
                area(109., 59., w - 125., 23.),
                13.,
                c.muted,
                false,
                false,
            )?;
            if progress == 0 && !REMOVE {
                if state & FIXED != 0 {
                    a.text(
                        if state & MACHINE != 0 {
                            "Installed for all users"
                        } else {
                            "Installed for this account"
                        },
                        area(28., 99., w - 56., 30.),
                        14.,
                        c.link,
                        true,
                        false,
                    )?;
                }
                a.text(
                    "Installation folder",
                    area(28., 148., 230., 24.),
                    13.,
                    c.ink,
                    true,
                    false,
                )?;
                let input = area(28., 182., w - 56., 40.);
                a.panel(input, 7., c.field);
                a.stroke(
                    input,
                    7.,
                    if entry { c.accent } else { c.edge },
                    if entry { 1.5 } else { 1. },
                );
            } else if (1..100).contains(&progress) {
                let bar = area(28., 143., w - 56., 5.);
                a.panel(bar, 2.5, c.field);
                let width = (w - 56.) * (state >> 16) as f32 / 100.;
                if width > 0. {
                    a.panel(area(28., 143., width, 5.), 2.5, c.accent);
                }
                a.text(
                    &format!("{progress}%"),
                    area(w - 84., 108., 56., 24.),
                    13.,
                    c.ink,
                    true,
                    true,
                )?;
            }
            Ok(())
        });
        let size = scale(h, 64);
        if ps.rcPaint.top < scale(h, 90)
            && let Ok(icon) = Icon::load(size)
        {
            let _ = DrawIconEx(
                dc,
                scale(h, 27),
                scale(h, 22),
                icon.0,
                size,
                size,
                0,
                None,
                DI_NORMAL,
            );
        }
        let _ = EndPaint(h, &ps);
    }
}
