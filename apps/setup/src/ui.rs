//! All control access remains on the UI thread. The worker posts scalar milestones.
use super::*;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc,
};
use windows::{
    UI::ViewManagement::*,
    Win32::{
        Foundation::*,
        Graphics::{Dwm::*, Gdi::*},
        UI::{Controls::*, HiDpi::*, Input::KeyboardAndMouse::*},
    },
    core::PCWSTR,
};
mod paint;
mod prompt;

const CLICK: u32 = WM_APP + 1;
const UPDATE: u32 = WM_APP + 2;
const END: u32 = WM_APP + 3;
const DRAW_FAILED: u32 = WM_APP + 5;
const REFLOW: u32 = WM_APP + 4;
const ASK: u32 = WM_APP + 6;
const PATH: i32 = 11;
const ADVANCED: i32 = 12;
const LICENSE: i32 = 13;
const START: i32 = 14;
const CANCEL: i32 = 15;
const LAUNCH: i32 = 16;
const MENU: i32 = 20;
const CURRENT: i32 = 21;
const EVERYONE: i32 = 22;
const FIXED: isize = 4096;
const MACHINE: isize = 8192;
const RESUMED: isize = 16384;
const DARK: isize = 256;
const OPEN: isize = 512;
const WIDTH: i32 = 496;
const FOOTER: i32 = 76;
const CONTRAST: isize = 2048;

fn child(h: HWND, id: i32) -> HWND {
    // SAFETY: controls are owned by the parent window through destruction.
    unsafe { GetDlgItem(Some(h), id).unwrap_or_default() }
}
fn label(h: HWND) -> String {
    let mut buf = [0u16; 512];
    // SAFETY: GetWindowTextW bounds writes to buf.
    let n = unsafe { GetWindowTextW(h, &mut buf) };
    String::from_utf16_lossy(&buf[..n as usize])
}
fn scale(h: HWND, x: i32) -> i32 {
    // SAFETY: owner thread with a live window.
    (x * unsafe { GetDpiForWindow(h) } as i32 + 48) / 96
}
fn position(
    h: HWND,
    owner: Option<HWND>,
    state: isize,
    width: i32,
    height: i32,
    first: bool,
) -> Result<()> {
    let s = |x| scale(h, x);
    // SAFETY: owner and window live on this thread. Clamp to the current work area.
    unsafe {
        SetWindowLongPtrW(h, GWLP_USERDATA, state);
        let mut r = RECT {
            right: s(width),
            bottom: s(height),
            ..Default::default()
        };
        AdjustWindowRectExForDpi(
            &mut r,
            WS_CAPTION | WS_SYSMENU,
            false,
            Default::default(),
            GetDpiForWindow(h),
        )?;
        let (w, y) = (r.right - r.left, r.bottom - r.top);
        let mut monitor = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut monitor).ok()?;
        let work = monitor.rcWork;
        let mut current = RECT::default();
        GetWindowRect(h, &mut current)?;
        let mut anchor = work;
        if first && let Some(owner) = owner {
            GetWindowRect(owner, &mut anchor)?;
        }
        let position = |start: i32, end: i32, length: i32, at: i32, center: i32| {
            let last = (end - length).max(start);
            if first {
                ((center - length) / 2).clamp(start, last)
            } else {
                at.clamp(start, last)
            }
        };
        SetWindowPos(
            h,
            None,
            position(
                work.left,
                work.right,
                w,
                current.left,
                anchor.left + anchor.right,
            ),
            position(
                work.top,
                work.bottom,
                y,
                current.top,
                anchor.top + anchor.bottom,
            ),
            w,
            y,
            SWP_NOZORDER,
        )?;
        Ok(())
    }
}
fn layout(h: HWND, state: isize, first: bool) -> Result<HFONT> {
    let s = |x| scale(h, x);
    let progress = state & 255;
    let active = progress == 0;
    let advanced = active && !REMOVE && state & OPEN != 0;
    let done = progress == 100;
    let height = if advanced {
        458
    } else if active && !REMOVE {
        358
    } else if active || done {
        194
    } else {
        252
    };
    // SAFETY: all children exist, all sizes are logical units converted once.
    unsafe {
        position(h, None, state, WIDTH, height, first)?;
        let font = paint::font(s(14), 400);
        let details = active && !REMOVE;
        for (id, x, y, w, b, visible) in [
            (CURRENT, 28, 99, 154, 30, details && state & FIXED == 0),
            (EVERYONE, 196, 99, 272, 30, details && state & FIXED == 0),
            (PATH, 40, 192, 416, 23, details),
            (MENU, 28, 232, 268, 32, details),
            (ADVANCED, 320, 232, 144, 32, details),
            (17, 30, 269, 432, 28, advanced),
            (18, 30, 300, 432, 28, advanced),
            (19, 30, 331, 432, 28, advanced),
            (LICENSE, 20, height - 56, 84, 36, active),
            (
                CANCEL,
                if active { 236 } else { 364 },
                height - 56,
                104,
                36,
                !done && progress < 90,
            ),
            (START, 350, height - 56, 118, 36, active || done),
            (
                LAUNCH,
                28,
                height - 53,
                236,
                30,
                done && !REMOVE && state & RESUMED == 0,
            ),
        ] {
            let c = child(h, id);
            SendMessageW(
                c,
                WM_SETFONT,
                Some(WPARAM(font.0 as usize)),
                Some(LPARAM(0)),
            );
            SetWindowPos(
                c,
                None,
                s(x),
                s(y),
                s(w),
                s(b),
                SWP_NOZORDER
                    | if visible {
                        SWP_SHOWWINDOW
                    } else {
                        SWP_HIDEWINDOW
                    },
            )?;
        }
        SetWindowTextW(
            child(h, ADVANCED),
            if advanced {
                w!("Fewer options")
            } else {
                w!("More options")
            },
        )?;
        if done {
            SetWindowTextW(child(h, START), w!("Finish"))?;
        }
        let _ = InvalidateRect(Some(h), None, true);
        Ok(font)
    }
}
fn checked(h: HWND, id: i32) -> bool {
    // SAFETY: only called with a live setup window and one of its own controls.
    unsafe { SendMessageW(child(h, id), BM_GETCHECK, None, None).0 == 1 }
}

fn choose(h: HWND, id: i32) {
    // SAFETY: these children are owned by this setup window. Update both
    // members of the radio group before queuing the path change.
    unsafe {
        let set = |control, on: bool| {
            SendMessageW(
                child(h, control),
                BM_SETCHECK,
                Some(WPARAM(on as usize)),
                None,
            );
        };
        if matches!(id, CURRENT | EVERYONE) {
            set(CURRENT, id == CURRENT);
            set(EVERYONE, id == EVERYONE);
        } else {
            set(id, !checked(h, id));
        }
    }
}

unsafe extern "system" fn procedure(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    // SAFETY: Windows dispatches synchronously on the window owner thread.
    // Defer actions to the outer pump to avoid re-entering transaction logic.
    unsafe {
        match msg {
            WM_COMMAND
                if w.0 & 0xffff == PATH as usize
                    && matches!((w.0 >> 16) as u32, EN_SETFOCUS | EN_KILLFOCUS) =>
            {
                let _ = InvalidateRect(Some(h), None, false);
            }
            WM_COMMAND if w.0 >> 16 == 0 => {
                let id = (w.0 & 65535) as i32;
                if (LAUNCH..=EVERYONE).contains(&id) && l.0 != 0 && child(h, id).0 as isize == l.0 {
                    choose(h, id);
                    if id <= MENU {
                        return LRESULT(0);
                    }
                }
                let _ = PostMessageW(Some(h), CLICK, WPARAM(id as usize), LPARAM(0));
            }
            WM_CLOSE => {
                let _ = PostMessageW(Some(h), CLICK, WPARAM(CANCEL as usize), LPARAM(0));
            }
            WM_SETTINGCHANGE | WM_THEMECHANGED => {
                let _ = PostMessageW(Some(h), REFLOW, WPARAM(0), LPARAM(0));
            }
            WM_DPICHANGED => {
                let rect = *(l.0 as *const RECT);
                let _ = SetWindowPos(
                    h,
                    None,
                    rect.left,
                    rect.top,
                    0,
                    0,
                    SWP_NOZORDER | SWP_NOSIZE,
                );
                let _ = PostMessageW(Some(h), REFLOW, WPARAM(0), LPARAM(0));
            }
            WM_NCDESTROY => {
                paint::release(h);
                return DefWindowProcW(h, msg, w, l);
            }
            WM_PAINT => paint::window(h),
            WM_ERASEBKGND => return LRESULT(1),
            WM_DRAWITEM => {
                let item = &*(l.0 as *const DRAWITEMSTRUCT);
                if (LAUNCH..=EVERYONE).contains(&(item.CtlID as i32)) {
                    paint::option(h, item);
                } else {
                    paint::button(h, item);
                }
                return LRESULT(1);
            }
            WM_CTLCOLORSTATIC | WM_CTLCOLOREDIT => {
                return paint::control(
                    h,
                    HDC(w.0 as *mut _),
                    msg == WM_CTLCOLOREDIT || HWND(l.0 as *mut _) == child(h, PATH),
                );
            }
            _ => return DefWindowProcW(h, msg, w, l),
        }
    }
    LRESULT(0)
}

fn register(class: PCWSTR) -> Result<HINSTANCE> {
    // SAFETY: each static class name is registered once on the UI thread.
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let instance = HINSTANCE(GetModuleHandleW(None)?.0);

        let data = WNDCLASSW {
            hInstance: instance,
            lpszClassName: class,
            lpfnWndProc: Some(procedure),
            cbWndExtra: size_of::<isize>() as i32,
            hIcon: LoadIconW(Some(instance), PCWSTR(std::ptr::without_provenance(1)))?,
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            ..Default::default()
        };
        if RegisterClassW(&data) == 0 {
            return Err(io::Error::last_os_error().into());
        }
        Ok(instance)
    }
}

pub fn blocked(action: Action, installed: &str) -> Result<()> {
    register(prompt::CLASS)?;
    prompt::version(None, action, installed)?;
    Ok(())
}

pub fn show(mut p: Plan, mut log: fs::File, action: Action) -> Result<()> {
    let cancel = Arc::new(AtomicBool::new(false));
    let mut worker = None;
    // A fresh reply channel binds each decision to exactly one pending question.
    // The window message only wakes the pump, it cannot supply a decision.
    let (requests, pending) = mpsc::channel::<(Question, mpsc::SyncSender<Result<bool>>)>();

    // SAFETY: one window and message pump on the creating thread. Children borrow
    // the current font until replaced or destroyed. Window messages carry no pointers
    // from the worker, which is joined before closing the window.
    unsafe {
        let class = w!("MinFrame.Setup");
        let instance = register(class)?;
        register(prompt::CLASS)?;
        let h = CreateWindowExW(
            Default::default(),
            class,
            &HSTRING::from(TITLE),
            WS_CAPTION | WS_SYSMENU | WS_CLIPCHILDREN,
            0,
            0,
            500,
            400,
            None,
            None,
            Some(instance),
            None,
        )?;
        paint::initialize(h, None)?;
        let mut icons = paint::Icons::load(h)?;
        let primary = match action {
            Action::Install => "Install",
            Action::Uninstall => "Uninstall",
            Action::Repair => "Repair",
            Action::Update => "Update",
            _ => return Err(invalid("Unsupported setup action.")),
        };
        let mut user_path = p.path.clone();
        if p.machine && p.previous.is_none() {
            user_path = platform::local()?.join("Programs").join("MinFrame");
        }
        for (id, text) in [
            (CURRENT, "Just me"),
            (EVERYONE, "All users (requires administrator)"),
            (PATH, p.path.to_string_lossy().as_ref()),
            (MENU, "Create a Start menu shortcut"),
            (ADVANCED, "More options"),
            (17, "Create a desktop shortcut"),
            (18, "Show MinFrame in Open with"),
            (19, "Add Play with MinFrame to Explorer"),
            (LICENSE, "Licenses"),
            (CANCEL, "Cancel"),
            (START, primary),
            (LAUNCH, "Launch MinFrame"),
        ] {
            let edit = id == PATH;
            let style = if edit { ES_AUTOHSCROLL } else { BS_OWNERDRAW };
            let c = CreateWindowExW(
                Default::default(),
                if edit { w!("EDIT") } else { w!("BUTTON") },
                &HSTRING::from(text),
                WS_CHILD
                    | WS_TABSTOP
                    | WINDOW_STYLE(style as u32)
                    | if id == CURRENT || edit {
                        WS_GROUP
                    } else {
                        WINDOW_STYLE(0)
                    },
                0,
                0,
                1,
                1,
                Some(h),
                Some(HMENU(id as usize as *mut _)),
                Some(instance),
                None,
            )?;
            if id >= LAUNCH {
                paint::style_checkbox(c)?;
            } else if !edit {
                paint::track_button(c)?;
            }
            if edit {
                SendMessageW(c, EM_SETLIMITTEXT, Some(WPARAM(190)), None);
                SendMessageW(
                    c,
                    EM_SETREADONLY,
                    Some(WPARAM((p.previous.is_some() || p.machine) as usize)),
                    None,
                );
            }
            if id == LAUNCH
                || id == if p.machine { EVERYONE } else { CURRENT }
                || (17..=MENU).contains(&id) && p.options.as_bytes()[(id - 17) as usize] == b'1'
            {
                SendMessageW(c, BM_SETCHECK, Some(WPARAM(1)), None);
            }
        }
        let mut state = paint::theme(h);
        if p.previous.is_some() {
            state |= FIXED;
        }
        if p.machine {
            state |= MACHINE;
        }
        let mut motion = paint::motion(state);
        let mut shown = 0isize;
        let mut font = layout(h, state, true)?;
        let _ = ShowWindow(h, SW_SHOW);
        let _ = SetFocus(Some(child(h, if REMOVE { CANCEL } else { START })));
        if p.progress {
            PostMessageW(Some(h), CLICK, WPARAM(START as usize), LPARAM(0))?;
        }
        let mut msg = MSG::default();
        let result = loop {
            if GetMessageW(&mut msg, None, 0, 0).0 <= 0 {
                break Err(Failure(1602, "Window closed".into()));
            }

            let mut id = msg.wParam.0 as i32;
            match msg.message {
                DRAW_FAILED => {
                    if worker.is_some() {
                        continue;
                    }
                    break Err(invalid(
                        "Unable to draw setup. Please reopen MinFrame Setup.",
                    ));
                }
                ASK => {
                    if let Ok((question, reply)) = pending.try_recv() {
                        // No progress animation or timer wakeups while a question is open.
                        let _ = KillTimer(Some(h), 1);
                        shown = state & 255;
                        state = (state & 0xffff) | (shown << 16);
                        SetWindowLongPtrW(h, GWLP_USERDATA, state);
                        let _ = InvalidateRect(Some(h), None, false);
                        let answer = if cancel.load(Ordering::Acquire) || p.silent {
                            Ok(false)
                        } else {
                            prompt::files(h, question)
                        };
                        let _ = reply.send(answer);
                    }
                    continue;
                }
                UPDATE => {
                    // The join result, not a progress report, enables Finish.
                    let target = (msg.wParam.0 as isize).min(99);
                    state = (state & !255) | target;
                    // Ease only up to a milestone already reported by the worker.
                    if motion && target < 100 && SetTimer(Some(h), 1, 16, None) != 0 {
                        state = (state & 0xffff) | (shown << 16);
                    } else {
                        shown = target;
                        state = (state & 0xffff) | (target << 16);
                    }
                }
                WM_TIMER if msg.wParam.0 == 1 => {
                    let target = state & 255;
                    shown += ((target - shown) + 2) / 3;
                    if shown >= target {
                        let _ = KillTimer(Some(h), 1);
                    }
                    state = (state & 0xffff) | (shown << 16);
                    SetWindowLongPtrW(h, GWLP_USERDATA, state);
                    let bar = RECT {
                        left: scale(h, 26),
                        right: scale(h, WIDTH - 26),
                        top: scale(h, 138),
                        bottom: scale(h, 154),
                    };
                    let _ = InvalidateRect(Some(h), Some(&bar), false);
                    continue;
                }
                REFLOW => {
                    state = (state & !(DARK | CONTRAST)) | paint::theme(h);
                    motion = paint::motion(state);
                    icons = paint::Icons::load(h)?;
                }
                END => {
                    let Some(job): Option<std::thread::JoinHandle<Result<bool>>> = worker.take()
                    else {
                        continue;
                    };
                    let result = job
                        .join()
                        .map_err(|_| invalid("Installation interrupted."))?;
                    if p.progress || result.is_err() || (REMOVE && p.machine) {
                        break result.map(|_| ());
                    }
                    if result? {
                        state |= RESUMED;
                    }
                    let _ = KillTimer(Some(h), 1);
                    state = (state & !255) | 100;
                }
                WM_KEYDOWN
                    if (i32::from(VK_LEFT.0)..=i32::from(VK_DOWN.0)).contains(&id)
                        && matches!(GetDlgCtrlID(msg.hwnd), CURRENT | EVERYONE) =>
                {
                    let next = if msg.hwnd == child(h, CURRENT) {
                        EVERYONE
                    } else {
                        CURRENT
                    };
                    let radio = child(h, next);
                    let _ = SetFocus(Some(radio));
                    SendMessageW(radio, BM_CLICK, None, None);
                    continue;
                }
                CLICK if msg.hwnd != h => continue,
                CLICK | WM_KEYDOWN if msg.message == CLICK || matches!(id, 13 | 27) => {
                    if msg.message == WM_KEYDOWN {
                        id = if id == 27 || msg.hwnd == child(h, CANCEL) {
                            CANCEL
                        } else if msg.hwnd == child(h, ADVANCED) {
                            ADVANCED
                        } else if msg.hwnd == child(h, LICENSE) {
                            LICENSE
                        } else {
                            START
                        }
                    }
                    match id {
                        CANCEL | 2 if worker.is_some() => {
                            if state & 255 < 90 {
                                cancel.store(true, Ordering::Release);
                                SetWindowTextW(child(h, CANCEL), w!("Stopping…"))?;
                            }
                            continue;
                        }
                        CANCEL | 2 => {
                            break if state & 255 == 100 {
                                Ok(())
                            } else {
                                Err(Failure(1602, "Cancelled".into()))
                            };
                        }
                        START if worker.is_some() => continue,
                        START if state & 255 == 100 => {
                            if !REMOVE && state & RESUMED == 0 && checked(h, LAUNCH) {
                                process::Command::new(p.path.join("minframe.exe"))
                                    .current_dir(&p.path)
                                    .spawn()?;
                            }
                            break Ok(());
                        }
                        CURRENT | EVERYONE
                            if p.previous.is_none() && worker.is_none() && state & 255 == 0 =>
                        {
                            if p.machine == checked(h, EVERYONE) {
                                continue;
                            }
                            if !p.machine {
                                user_path = label(child(h, PATH)).into();
                            }
                            p.machine = checked(h, EVERYONE);
                            p.path = if p.machine {
                                state |= MACHINE;
                                platform::program_files()?.join("MinFrame")
                            } else {
                                state &= !MACHINE;
                                user_path.clone()
                            };
                            SetWindowTextW(child(h, PATH), &HSTRING::from(p.path.as_os_str()))?;
                            SendMessageW(
                                child(h, PATH),
                                EM_SETREADONLY,
                                Some(WPARAM(p.machine as usize)),
                                None,
                            );
                            // The scope changes the edit field, never the layout.
                            SetWindowLongPtrW(h, GWLP_USERDATA, state);
                            continue;
                        }
                        ADVANCED => state ^= OPEN,
                        LICENSE => {
                            MessageBoxW(
                                Some(h),
                                &HSTRING::from(include_str!(
                                    "../../../packaging/windows/NOTICE.txt"
                                )),
                                w!("MinFrame licenses"),
                                MB_OK,
                            );
                            continue;
                        }
                        START => {
                            p.path = label(child(h, PATH)).into();
                            p.options = (17..=MENU)
                                .map(|id| if checked(h, id) { '1' } else { '0' })
                                .collect();
                            let approved = match platform::approve(&p, &|q| prompt::files(h, q)) {
                                Ok(players) => players,
                                Err(error) => break Err(error),
                            };
                            if !p.silent
                                && approved.is_empty()
                                && !prompt::version(Some(h), action, &p.version)?
                            {
                                continue;
                            }
                            let plan = p.clone();
                            let stop = cancel.clone();
                            let requests = requests.clone();
                            let mut output = log.try_clone()?;
                            let hwnd = h.0 as usize;
                            state = (state & !255) | 1;
                            worker = Some(std::thread::spawn(move || {
                                let post = |message, value| {
                                    let _ = PostMessageW(
                                        Some(HWND(hwnd as *mut _)),
                                        message,
                                        WPARAM(value),
                                        LPARAM(0),
                                    );
                                };
                                let ask = |question| {
                                    let cancelled = || Failure(1602, "Setup closed.".into());
                                    if stop.load(Ordering::Acquire) {
                                        return Err(cancelled());
                                    }
                                    let (reply, decision) = mpsc::sync_channel(1);
                                    requests.send((question, reply)).map_err(|_| cancelled())?;
                                    PostMessageW(
                                        Some(HWND(hwnd as *mut _)),
                                        ASK,
                                        WPARAM(0),
                                        LPARAM(0),
                                    )?;
                                    decision.recv().map_err(|_| cancelled())?
                                };
                                let result = transaction::execute(
                                    &plan,
                                    approved,
                                    &mut output,
                                    &|n, _| post(UPDATE, n as usize),
                                    &stop,
                                    &ask,
                                );
                                post(END, 0);
                                result
                            }));
                        }
                        _ => continue,
                    }
                }
                _ => {
                    if !IsDialogMessageW(h, &msg).as_bool() {
                        let _ = TranslateMessage(&msg);
                        DispatchMessageW(&msg);
                    }
                    continue;
                }
            }
            let old = font;
            font = layout(h, state, false)?;
            let _ = DeleteObject(old.into());
            if state & 255 == 100 {
                let _ = SetFocus(Some(child(h, START)));
            }
        };
        // Disconnect unanswered questions before waiting for the worker.
        drop(pending);
        if let Some(job) = worker {
            let _ = job.join();
        }
        DestroyWindow(h)?;
        drop(icons);
        let _ = DeleteObject(font.into());
        writeln!(log, "window closed")?;
        result
    }
}
