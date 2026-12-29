//! Sole UI-thread owner of interaction state. No client calls from window callbacks.
use super::{overlay::Overlay, shell, *};
use player_core::{Effects, ui::*};
use std::path::Path;
use windows::Win32::UI::{HiDpi::GetDpiForWindow, Input::KeyboardAndMouse::*, Shell::HDROP};
mod actions;
const SLOW: usize = 15;
const CLOCK: usize = 11;
const HIDE: usize = 12;
const EXIT: usize = 13;
const CLICK: usize = 14;
const LEAVE: u32 = 0x2a3;
const NC_LEAVE: u32 = 0x2a2;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tick {
    Off,
    Controls,
    Taskbar(u32),
}

pub(super) enum Request {
    None,
    Open(Playlist),
    Select(usize),
    Stop,
    Quit,
    Toggle,
    Pass,
}
pub(super) struct Frontend {
    pub ui: Ui,
    pub overlay: Overlay,
    scale: f32,
    clock: Tick,
    taskbar: taskbar::Taskbar,
    hide: bool,
    diagnostics: bool,
    failed: bool,
    slow: bool,
}
impl Frontend {
    pub fn new(settings: &Settings, files: &[Media], diagnostics: bool) -> Self {
        let a = shell::load().unwrap_or_else(|e| {
            eprintln!("event=invalid_preferences error={e:?}");
            Appearance::default()
        });
        let mut ui = Ui::new(
            a,
            shell::preferences(settings.effects == Effects::Minimal, false),
        );
        ui.presets = shell::presets();
        let mut f = Self {
            ui,
            overlay: Overlay::default(),
            scale: 1.,
            clock: Tick::Off,
            taskbar: taskbar::Taskbar::default(),
            hide: false,
            diagnostics,
            failed: false,
            slow: false,
        };
        f.playlist(files);
        f
    }
    pub fn playlist(&mut self, files: &[Media]) {
        self.ui.files = files
            .iter()
            .map(|m| {
                Path::new(m.path())
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect()
    }
    pub fn start(&mut self, i: usize, w: &Window) -> Result<()> {
        self.slow = false;
        Self::cancel(w, CLICK);
        w.timer(SLOW, 350)?;
        let u = &mut self.ui;
        u.current = i;
        u.title = u.files[i].clone();
        u.stage = Stage::Loading;
        u.details = Details::default();
        u.dismiss();
        u.focus = None;
        u.hover = None;
        u.pressed = None;
        u.preview = None;
        u.show();
        Ok(())
    }
    pub fn sync(&mut self, t: &Transport, p: &Player) {
        let u = &mut self.ui;
        u.volume = t.volume;
        u.speed = t.speed;
        if matches!(t.state, State::Playing | State::Paused) {
            if !u.playing() {
                u.details.chapters = p.chapters();
                u.details.video = p.video_info();
                u.details.duration = p.duration().unwrap_or(0.);
                u.show();
            }
            u.stage = if t.state == State::Playing {
                Stage::Playing
            } else {
                Stage::Paused
            };
            u.details.position = p.position().unwrap_or(0.);
        }
    }
    pub fn suppress(&mut self, w: &Window) {
        Self::cancel(w, SLOW);
        Self::cancel(w, CLOCK);
        self.clock = Tick::Off;
        // SAFETY: current window is still owned by the UI thread.
        let dpi = unsafe { GetDpiForWindow(w.hwnd) };
        self.taskbar.update(w.hwnd, &self.ui, dpi, self.diagnostics);
        self.slow = false;
        self.ui.hover = None;
        self.ui.focus = None;
    }
    pub fn reset_view(&mut self) {
        self.overlay = Overlay::default();
        self.failed = false
    }
    fn cancel(w: &Window, id: usize) {
        // SAFETY: only this window's named timers. Already removed timers are harmless.
        unsafe {
            let _ = KillTimer(Some(w.hwnd), id);
        }
    }
    fn wake(&mut self, w: &Window) {
        self.ui.show();
        if self.hide {
            Self::cancel(w, HIDE);
            self.hide = false
        }
    }
    pub fn paint(&mut self, w: &Window, session: &Session) -> Result<()> {
        let size = w.size()?;
        // SAFETY: synchronous DPI query on owned window.
        let dpi = unsafe { GetDpiForWindow(w.hwnd) };
        let u = &mut self.ui;
        // SAFETY: read the live HWND so system commands, drag restore and Snap agree.
        u.maximized = unsafe { IsZoomed(w.hwnd).as_bool() };
        u.policy.no_blur = self.failed || session.output != Output::Sdr || !u.playing();
        let (mut width, mut height, mut s) = viewport(size, dpi, &u.a, u.fullscreen);
        // Fit a desktop settings workspace without scaling text below a physical pixel per unit.
        // Larger explicit user scaling keeps the compact menu on constrained screens.
        let scale_key = if u.fullscreen {
            Key::FullScale
        } else {
            Key::Scale
        };
        if u.appearance_open() && size.0 >= 1060 && size.1 >= 458 && u.a.number(scale_key) <= 100. {
            s = s.min((size.0 as f32 / 1320.).min(size.1 as f32 / 480.).max(1.));
            width = size.0 as f32 / s;
            height = size.1 as f32 / s;
        }
        self.scale = s;
        let minimized = size.0 == 0 || size.1 == 0;
        if u.stage != Stage::Loading {
            Self::cancel(w, SLOW)
        }
        if minimized || u.stage == Stage::Loading && !self.slow {
            u.frame.panels.clear()
        } else {
            drawing::layout(u, width, height)
        }
        w.chrome(u, s)?;
        w.access.update(w.hwnd, u, s);
        self.taskbar.update(w.hwnd, u, dpi, self.diagnostics);
        let tick = if !minimized && u.stage == Stage::Playing && u.controls() && !u.dashboard() {
            Tick::Controls
        } else {
            self.taskbar
                .hidden_interval(u)
                .map_or(Tick::Off, Tick::Taskbar)
        };
        if tick != self.clock {
            match tick {
                Tick::Controls => w.timer(CLOCK, 200)?,
                Tick::Taskbar(ms) => w.timer(CLOCK, ms)?,
                Tick::Off => Self::cancel(w, CLOCK),
            }
            self.clock = tick;
        }
        let hide = u.playing() && u.visible && !u.pinned() && !minimized;
        if hide != self.hide {
            if hide {
                w.timer(HIDE, (u.a.number(Key::Timeout) * 1000.) as u32)?
            } else {
                Self::cancel(w, HIDE)
            }
            self.hide = hide
        }
        let result = self.overlay.render(&session.view, u, s);
        let delay = match result {
            Ok(v) => v,
            Err(e) => {
                eprintln!("event=overlay_retry error={e:?} fallback=translucent");
                self.overlay = Overlay::default();
                self.failed = true;
                u.policy.no_blur = true;
                drawing::layout(u, width, height);
                self.overlay.render(&session.view, u, s)?
            }
        };
        if let Some(ms) = delay {
            w.timer(EXIT, ms)?
        } else {
            Self::cancel(w, EXIT)
        }
        Ok(())
    }
    pub fn report(&self) {
        let u = &self.ui;
        eprintln!(
            "event=ui stage={:?} requested={} effective={:?} menu={:?} layout={} theme={} visible={} scale={} motion_ms={} focus={:?} volume={} muted={}",
            u.stage,
            u.a.value(Key::Material),
            u.frame
                .panels
                .iter()
                .find(|p| p.kind == Kind::Transport)
                .map(|p| p.material),
            u.popup.as_ref().map(|p| p.menu),
            u.a.value(Key::Layout),
            u.a.value(Key::Theme),
            u.controls(),
            self.scale,
            u.policy.duration(&u.a, 185),
            u.focus,
            u.volume,
            u.muted
        );
    }
    fn slider(
        &mut self,
        act: Action,
        x: f32,
        p: &mut Player,
        t: &mut Transport,
        commit: bool,
    ) -> Result<()> {
        let u = &mut self.ui;
        if let Some(n) = u.frame.node(act) {
            let fraction = n.rect.fraction(x);
            if let Action::Adjust(k) = act {
                u.a.adjust(k, fraction);
                if commit {
                    shell::save(&u.a)?
                }
            } else if act == Action::Seek {
                if commit {
                    u.preview = None;
                    p.seek_to(fraction as f64 * u.details.duration)?
                } else {
                    u.preview = Some(fraction)
                }
            } else {
                let v = (fraction * 100.).round() as u8;
                if t.volume != v {
                    p.send(Command::Volume(v))?;
                    t.volume = v;
                    u.volume = v
                }
                if u.muted {
                    p.mute(false)?;
                    u.muted = false
                }
            }
        }
        Ok(())
    }
    pub fn input(
        &mut self,
        msg: &MSG,
        w: &Window,
        p: &mut Player,
        t: &mut Transport,
    ) -> Result<Request> {
        let key = msg.wParam.0;
        // Keep HTMAXBUTTON for Snap, but feed its presses through the same
        // capture and release-inside checks as all other caption buttons.
        let mut client = *msg;
        if key == HTMAXBUTTON as usize
            && self.ui.frame.node(Action::Maximize).is_some()
            && matches!(
                msg.message,
                WM_NCLBUTTONDOWN | WM_NCLBUTTONDBLCLK | WM_NCLBUTTONUP
            )
        {
            let mut xy = POINT {
                x: msg.lParam.0 as i16 as i32,
                y: (msg.lParam.0 >> 16) as i16 as i32,
            };
            // SAFETY: convert screen coordinates in a local POINT for the dispatch HWND.
            unsafe {
                windows::Win32::Graphics::Gdi::ScreenToClient(w.hwnd, &mut xy).ok()?;
            }
            client.message = if msg.message == WM_NCLBUTTONUP {
                WM_LBUTTONUP
            } else {
                WM_LBUTTONDOWN
            };
            client.lParam = LPARAM((xy.x as u16 as isize) | ((xy.y as u16 as isize) << 16));
        }
        let msg = &client;
        let repeat = msg.lParam.0 & (1 << 30) != 0;
        let mut action = None;
        let mut anchor = None;
        let mut step = 1;
        let keyboard = msg.message == WM_KEYDOWN;
        let s = self.scale;
        let point = (
            (msg.lParam.0 as i16) as f32 / s,
            ((msg.lParam.0 >> 16) as i16) as f32 / s,
        );
        let u = &mut self.ui;
        match msg.message {
            window::TASKBAR => self.taskbar.connect(),
            access::INVOKE | access::RANGE | access::FOCUS => {
                if let Some(a) = w.access.action(key) {
                    if msg.message == access::FOCUS {
                        u.focus = Some(a)
                    } else if msg.message == access::INVOKE && !a.slider() {
                        action = Some(a)
                    } else if msg.message == access::RANGE
                        && a.slider()
                        && (0..=10000).contains(&msg.lParam.0)
                        && let Some(n) = u.frame.node(a)
                    {
                        let x = n.rect.x + n.rect.w * msg.lParam.0 as f32 / 10000.;
                        self.slider(a, x, p, t, true)?;
                    }
                }
            }
            WM_TIMER if key == SLOW => {
                Self::cancel(w, SLOW);
                self.slow = true
            }
            WM_TIMER if key == CLOCK => {
                if self.clock == Tick::Off {
                    return Ok(Request::Pass);
                }
                if let Some(v) = p.position() {
                    u.details.position = v
                }
                if matches!(self.clock, Tick::Taskbar(_)) {
                    // SAFETY: query DPI for the live, owned window only.
                    let dpi = unsafe { GetDpiForWindow(w.hwnd) };
                    self.taskbar.update(w.hwnd, u, dpi, self.diagnostics);
                    if self.taskbar.hidden_interval(u).is_none() {
                        Self::cancel(w, CLOCK);
                        self.clock = Tick::Off;
                    }
                    return Ok(Request::Pass);
                }
                u.details.buffered = p.cache_end();
            }
            WM_TIMER if key == EXIT => Self::cancel(w, EXIT),
            WM_TIMER if key == HIDE => {
                Self::cancel(w, HIDE);
                self.hide = false;
                if !u.pinned() {
                    u.visible = false;
                    u.hover = None
                }
            }
            WM_TIMER if key == CLICK => {
                Self::cancel(w, CLICK);
                if u.popup.is_none() && u.playing() {
                    action = Some(Button::Play.into())
                }
            }
            WM_DROPFILES => return Ok(Request::Open(shell::dropped(HDROP(key as *mut _))?)),
            WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_LBUTTONDBLCLK | WM_RBUTTONUP => {
                let down = msg.message == WM_LBUTTONDOWN;
                let hit = u.frame.hit(point);
                let moved = (point.0 - u.pointer.0).abs() + (point.1 - u.pointer.1).abs();
                if msg.message == WM_MOUSEMOVE
                    && moved < 2.
                    && u.pressed.is_none()
                    && hit == u.hover
                {
                    return Ok(Request::Pass);
                }
                if u.pointer.0 < 0. {
                    let mut track = TRACKMOUSEEVENT {
                        cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE,
                        hwndTrack: w.hwnd,
                        ..Default::default()
                    };
                    // SAFETY: Windows copies this request. No Rust state is registered.
                    unsafe {
                        let _ = TrackMouseEvent(&mut track);
                    }
                }
                u.pointer = point;
                let popup = u.frame.panels.iter().find(|p| p.kind == Kind::Popup);
                if !u.dashboard()
                    && popup.is_some_and(|p| !p.bounds.contains(point))
                    && !u.pressed.is_some_and(Action::slider)
                {
                    if down || msg.message == WM_RBUTTONUP || msg.message == WM_LBUTTONUP {
                        u.dismiss();
                        if u.pressed.take().is_some() {
                            // SAFETY: only end a press captured by our own window.
                            unsafe {
                                if GetCapture() == w.hwnd {
                                    let _ = ReleaseCapture();
                                }
                            }
                        }
                    }
                    return Ok(Request::None);
                }
                let same_hit = hit == u.hover;
                u.hover = hit;
                let h = w.size()?.1 as f32 / s;
                let activate = point.1 > h - 105.
                    || u.a.get(Key::Region) == 0
                    || u.a.get(Key::Region) == 2 && point.1 < 50.;
                if msg.message == WM_MOUSEMOVE {
                    if let Some(a) = u.pressed.filter(|a| a.slider()) {
                        self.slider(a, point.0, p, t, false)?
                    } else if activate && moved >= 2. {
                        let was = u.visible;
                        self.wake(w);
                        if same_hit && was == self.ui.visible && hit != Some(Action::Seek) {
                            if self.ui.playing() && self.ui.visible && !self.ui.pinned() {
                                w.timer(HIDE, (self.ui.a.number(Key::Timeout) * 1000.) as u32)?;
                                self.hide = true;
                            }
                            return Ok(Request::Pass);
                        }
                    }
                } else if msg.message == WM_RBUTTONUP {
                    Self::cancel(w, CLICK);
                    action = Some(Action::Menu(Menu::More));
                    anchor = Some(Rect::new(point.0, point.1, 0., 0.))
                } else if msg.message == WM_LBUTTONDBLCLK
                    && hit.is_none()
                    && !u.frame.contains(point)
                    && u.playing()
                {
                    Self::cancel(w, CLICK);
                    action = match u.a.get(Key::Double) {
                        0 => Some(Button::Fullscreen.into()),
                        1 => Some(Button::Play.into()),
                        _ => None,
                    }
                } else if down || msg.message == WM_LBUTTONDBLCLK {
                    u.focus = None;
                    u.pressed = hit;
                    if let Some(a) = hit {
                        // SAFETY: capture is released on button-up or cancellation.
                        unsafe {
                            SetCapture(w.hwnd);
                        }
                        if a.slider() {
                            self.slider(a, point.0, p, t, false)?
                        }
                    } else if u.playing() && !u.frame.contains(point) && u.a.get(Key::Click) != 2 {
                        if u.a.get(Key::Click) == 0 {
                            // SAFETY: read-only double-click interval.
                            w.timer(CLICK, unsafe { GetDoubleClickTime() })?
                        }
                        self.wake(w)
                    }
                } else if let Some(a) = u.pressed.take() {
                    // SAFETY: release our own thread's previous mouse capture.
                    unsafe {
                        let _ = ReleaseCapture();
                    }
                    if a.slider() {
                        self.slider(a, point.0, p, t, true)?
                    } else if hit == Some(a) {
                        action = Some(a)
                    }
                }
            }
            WM_NCMOUSEMOVE
                if key == HTMAXBUTTON as usize
                    && u.frame.node(Action::Maximize).is_some()
                    && u.hover != Some(Action::Maximize) =>
            {
                let mut track = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE | TME_NONCLIENT,
                    hwndTrack: w.hwnd,
                    ..Default::default()
                };
                // SAFETY: Windows copies the leave request. Forward hover to keep native Snap handling.
                unsafe {
                    let _ = TrackMouseEvent(&mut track);
                    DefWindowProcW(w.hwnd, msg.message, msg.wParam, msg.lParam);
                }
                u.hover = Some(Action::Maximize);
            }
            NC_LEAVE if u.hover == Some(Action::Maximize) => u.hover = None,
            LEAVE => {
                u.pointer = (-1., -1.);
                u.hover = None
            }
            window::CANCEL => {
                // A queued cancellation can arrive after the next press has acquired capture.
                // SAFETY: this only queries capture on the calling thread.
                if unsafe { GetCapture() } != w.hwnd {
                    u.pressed = None;
                    u.preview = None
                }
            }
            WM_MOUSEWHEEL => {
                let up = (key >> 16) as i16 > 0;
                if u.popup.is_some() {
                    if u.dashboard() {
                        return Ok(Request::None);
                    }
                    u.scroll(if up { -3 } else { 3 })
                } else if u.playing() {
                    match u.a.get(Key::Wheel) {
                        0 => {
                            let v = if up {
                                (t.volume + 5).min(100)
                            } else {
                                t.volume.saturating_sub(5)
                            };
                            p.send(Command::Volume(v))?;
                            t.volume = v;
                            u.volume = v
                        }
                        1 => p.seek_interactive(
                            u.a.number(Key::Seek) as i32 * if up { 1 } else { -1 },
                        )?,
                        _ => (),
                    }
                    self.wake(w)
                }
            }
            WM_KEYDOWN if u.pressed.is_some_and(Action::slider) => return Ok(Request::None),
            WM_KEYDOWN => {
                // SAFETY: query the current message queue's modifier state only.
                let (ctrl, shift) = unsafe { (GetKeyState(17) < 0, GetKeyState(16) < 0) };
                if key == 0x78 {
                    u.dismiss();
                    u.focus = None;
                    u.a.set(Key::Visibility, 0);
                    u.show();
                    shell::save(&u.a)?;
                } else if key == 0x5d || key == 0x79 && shift {
                    action = Some(Action::Menu(Menu::More))
                } else if ctrl && key == 0x4f {
                    action = Some(Action::Open)
                } else if ctrl && key == 0xbc {
                    action = Some(Action::Menu(Menu::Category(Page::Appearance)))
                } else if key == 0x1b && u.popup.is_some() {
                    u.dismiss()
                } else if key == 0x1b && u.focus.is_some() {
                    u.focus = None
                } else if key == 0x7a && !repeat {
                    u.dismiss();
                    return Ok(Request::Toggle);
                } else if key == 9 || u.popup.is_some() && matches!(key, 38 | 40) {
                    u.show();
                    if !u.controls() && u.popup.is_none() && u.playing() {
                        return Ok(Request::None);
                    }
                    let reverse = if key == 9 { shift } else { key == 38 };
                    if u.frame.panels.is_empty() {
                        drawing::layout(u, w.size()?.0 as f32 / s, w.size()?.1 as f32 / s)
                    }
                    u.navigate(reverse)
                } else if matches!(key, 13 | 32) && u.focus.is_some() && !repeat {
                    action = u.focus
                } else if u.popup.is_some() {
                    if matches!(key, 37 | 39)
                        && let Some(Action::Choose(k, i)) = u.focus
                    {
                        // Follow the visible card order, which differs from the on-disk indices.
                        let values: Vec<_> = u
                            .frame
                            .focusables()
                            .filter_map(|n| match n.action {
                                Some(Action::Choose(key, value)) if key == k => Some(value),
                                _ => None,
                            })
                            .collect();
                        if let Some(pos) = values.iter().position(|v| *v == i) {
                            let next = (pos as isize + if key == 37 { -1 } else { 1 })
                                .rem_euclid(values.len() as isize)
                                as usize;
                            action = Some(Action::Choose(k, values[next]));
                            u.focus = action;
                        }
                    } else if matches!(key, 37 | 39)
                        && matches!(u.focus, Some(Action::Choice(_) | Action::Adjust(_)))
                    {
                        action = u.focus;
                        step = if key == 37 { -1 } else { 1 }
                    } else if key == 37 {
                        action = pop_menu(u).parent().map(Action::Menu)
                    } else if key == 39 {
                        action = u.focus.filter(|a| matches!(a, Action::Menu(_)))
                    }
                } else if key == [0x46, 0x47, 0x58][u.a.get(Key::FullKey)] {
                    if !repeat {
                        return Ok(Request::Toggle);
                    }
                } else if key == [0x20, 0x4b, 0x50][u.a.get(Key::PlayKey)] && !repeat {
                    if u.playing() {
                        action = Some(Button::Play.into())
                    }
                } else if matches!(key, 37 | 39) && u.playing() {
                    if u.focus == Some(Button::Volume.into()) {
                        let v = if key == 39 {
                            (t.volume + 5).min(100)
                        } else {
                            t.volume.saturating_sub(5)
                        };
                        p.send(Command::Volume(v))?;
                        t.volume = v;
                        u.volume = v
                    } else {
                        p.seek_interactive(
                            u.a.number(Key::Seek) as i32 * if key == 37 { -1 } else { 1 },
                        )?
                    }
                    self.wake(w)
                } else if key == 0x49 {
                    self.report();
                    return Ok(Request::Pass);
                } else if !matches!(key, 0x20 | 0x46) {
                    return Ok(Request::Pass);
                }
            }
            _ => return Ok(Request::Pass),
        }
        if let Some(a) = action {
            let zone = anchor
                .or_else(|| self.ui.popup.as_ref().map(|p| p.anchor))
                .or_else(|| self.ui.frame.node(a).map(|n| n.rect))
                .unwrap_or(Rect::new(30., 36., 0., 0.));
            if a != Action::Button(Button::Play) {
                Self::cancel(w, CLICK)
            }
            let result = self.activate(a, zone, keyboard, step, (w, p, t));
            if matches!(
                a,
                Action::Open
                    | Action::Screenshot(_)
                    | Action::Folder
                    | Action::Color
                    | Action::Save
                    | Action::Export
                    | Action::Import
                    | Action::Delete(_)
                    | Action::Rename(_)
            ) {
                notify(w.hwnd.0 as usize)
            }
            let result = result?;
            if self.diagnostics {
                eprintln!("event=action id={a:?}");
                self.report()
            }
            self.wake(w);
            return Ok(result);
        }
        Ok(Request::None)
    }
}
fn pop_menu(u: &Ui) -> Menu {
    u.popup.as_ref().map_or(Menu::More, |p| p.menu)
}
