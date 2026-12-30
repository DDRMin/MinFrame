//! Owned modal questions use the same compositor and button controls as setup.
use super::*;

pub(super) const CLASS: PCWSTR = w!("MinFrame.Setup.Prompt");
const WIDTH: i32 = 464;
const HEIGHT: i32 = 222;

pub(super) struct Content {
    pub title: &'static str,
    pub subtitle: String,
    pub detail: &'static str,
    primary: &'static str,
    secondary: Option<&'static str>,
}

pub(super) fn version(owner: Option<HWND>, action: Action, old: &str) -> Result<bool> {
    let content = match action {
        Action::Update => Content {
            title: "Update MinFrame?",
            subtitle: format!("v{old}   →   v{VERSION}"),
            detail: "Your settings, presets and installation folder will stay the same.",
            primary: "Update",
            secondary: Some("Back"),
        },
        Action::Repair => Content {
            title: "Repair MinFrame?",
            subtitle: format!("Version {old} is already installed."),
            detail: "Setup will replace the app files and keep your settings.",
            primary: "Repair",
            secondary: Some("Back"),
        },
        Action::Newer => Content {
            title: "A newer version is installed",
            subtitle: format!("Installed v{old}   ·   Setup v{VERSION}"),
            detail: "Keep the installed version or use a newer installer.",
            primary: "Close",
            secondary: None,
        },
        Action::Unknown => Content {
            title: "Can't verify the version",
            subtitle: "The installed copy is unchanged.".into(),
            detail: "Remove MinFrame in Windows Settings before reinstalling.",
            primary: "Close",
            secondary: None,
        },
        _ => return Ok(true),
    };
    show(owner, content)
}

pub(super) fn files(owner: HWND, question: Question) -> Result<bool> {
    let content = match question {
        Question::ResumePlayer => Content {
            title: "Save and close MinFrame?",
            subtitle: "Setup will save your playback position.".into(),
            detail: "Your media will reopen at the same spot after setup.",
            primary: "Save and close",
            secondary: Some("Cancel"),
        },
        Question::LegacyPlayer => Content {
            title: "Close MinFrame?",
            subtitle: "This player can't save its place for setup.".into(),
            detail: "Note the playback time before continuing, or cancel setup.",
            primary: "Close and continue",
            secondary: Some("Cancel"),
        },
        Question::ClosePlayer => Content {
            title: "MinFrame is running",
            subtitle: "Closing MinFrame will stop playback.".into(),
            detail: "Close the installed player to continue, or cancel setup.",
            primary: "Close and continue",
            secondary: Some("Cancel"),
        },
        Question::RetryFiles => Content {
            title: "Files are still in use",
            subtitle: "Setup needs access to the app files.".into(),
            detail: "Close MinFrame and any app using its files, then try again.",
            primary: "Try again",
            secondary: Some("Cancel"),
        },
    };
    show(Some(owner), content)
}

fn arrange(h: HWND, owner: Option<HWND>, first: bool) -> Result<()> {
    position(h, owner, paint::theme(h), WIDTH, HEIGHT, first)?;
    let s = |x| scale(h, x);
    for (id, x, width) in [(START, WIDTH - 192, 164), (CANCEL, WIDTH - 310, 108)] {
        let button = child(h, id);
        if !button.is_invalid() {
            // SAFETY: only the prompt's own live controls are positioned.
            unsafe {
                SetWindowPos(
                    button,
                    None,
                    s(x),
                    s(HEIGHT - 56),
                    s(width),
                    s(36),
                    SWP_NOZORDER | SWP_SHOWWINDOW,
                )?;
            }
        }
    }
    // SAFETY: invalidate this window after a theme or scale change.
    unsafe {
        let _ = InvalidateRect(Some(h), None, true);
    }
    Ok(())
}

fn show(owner: Option<HWND>, content: Content) -> Result<bool> {
    // SAFETY: the owner is on this thread and remains alive through the modal
    // loop. Always restore it before destroying the prompt and releasing icons.
    unsafe {
        let instance = HINSTANCE(GetModuleHandleW(None)?.0);
        let mut anchor = RECT::default();
        if let Some(parent) = owner {
            GetWindowRect(parent, &mut anchor)?;
        }
        let h = CreateWindowExW(
            Default::default(),
            CLASS,
            &HSTRING::from(content.title),
            WS_CAPTION | WS_SYSMENU | WS_CLIPCHILDREN,
            anchor.left,
            anchor.top,
            400,
            200,
            owner,
            None,
            Some(instance),
            None,
        )?;
        let mut icons = None;
        if let Some(parent) = owner {
            let _ = EnableWindow(parent, false);
        }
        let result = (|| {
            let secondary = content.secondary;
            let primary = content.primary;
            paint::initialize(h, Some(content))?;
            icons = Some(paint::Icons::load(h)?);
            for (id, text) in [(CANCEL, secondary), (START, Some(primary))] {
                let Some(text) = text else { continue };
                let button = CreateWindowExW(
                    Default::default(),
                    w!("BUTTON"),
                    &HSTRING::from(text),
                    WS_CHILD | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
                    0,
                    0,
                    1,
                    1,
                    Some(h),
                    Some(HMENU(id as usize as *mut _)),
                    Some(instance),
                    None,
                )?;
                paint::track_button(button)?;
            }
            arrange(h, owner, true)?;
            let _ = ShowWindow(h, SW_SHOW);
            let _ = SetFocus(Some(child(
                h,
                if secondary.is_some() { CANCEL } else { START },
            )));
            let mut msg = MSG::default();
            loop {
                let status = GetMessageW(&mut msg, None, 0, 0).0;
                if status <= 0 {
                    if status == 0 {
                        PostQuitMessage(msg.wParam.0 as i32);
                    }
                    return Ok(false);
                }
                match msg.message {
                    CLICK if msg.hwnd == h => return Ok(msg.wParam.0 == START as usize),
                    WM_KEYDOWN if msg.wParam.0 == 27 => return Ok(false),
                    WM_KEYDOWN if msg.wParam.0 == 13 => return Ok(GetFocus() == child(h, START)),
                    DRAW_FAILED if msg.hwnd == h => {
                        return Err(invalid("Unable to draw setup prompt."));
                    }
                    REFLOW if msg.hwnd == h => {
                        arrange(h, owner, false)?;
                        icons = Some(paint::Icons::load(h)?);
                    }
                    _ if !IsDialogMessageW(h, &msg).as_bool() => {
                        let _ = TranslateMessage(&msg);
                        DispatchMessageW(&msg);
                    }
                    _ => {}
                }
            }
        })();
        if let Some(parent) = owner {
            let _ = EnableWindow(parent, true);
            let _ = SetActiveWindow(parent);
            let focus = if IsWindowVisible(child(parent, START)).as_bool() {
                START
            } else {
                CANCEL
            };
            let _ = SetFocus(Some(child(parent, focus)));
            let _ = PostMessageW(Some(parent), REFLOW, WPARAM(0), LPARAM(0));
        }
        DestroyWindow(h)?;
        drop(icons);
        result
    }
}
