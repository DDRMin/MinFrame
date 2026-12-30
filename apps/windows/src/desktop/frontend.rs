//! Sole UI-thread owner of interaction state. No client calls from window callbacks.
use super::{overlay::Overlay, shell, *};
use player_core::{Effects, ui::*};
use std::path::{Path, PathBuf};
use windows::Win32::UI::{HiDpi::GetDpiForWindow, Input::KeyboardAndMouse::*, Shell::HDROP};
mod actions;
mod editing;
mod keys;
const SLOW: usize = 15;
const CLOCK: usize = 11;
const HIDE: usize = 12;
const EXIT: usize = 13;
const CLICK: usize = 14;
const CURSOR: usize = 16;
const SEEK_TIMEOUT: usize = 17;
const SEEK_TIMEOUT_MS: u32 = 5000;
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
    Open(Vec<PathBuf>),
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
    seek_watch: Option<(f64, Instant)>,
    taskbar: taskbar::Taskbar,
    hide: bool,
    cursor_active: bool,
    diagnostics: bool,
    failed: bool,
    loading_visible: bool,
    last_speed: u16,
    click: Option<Chord>,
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
        match shell::load_keys(&ui.a) {
            Ok(keys) => ui.bindings = keys,
            Err(e) => eprintln!("event=invalid_shortcuts error={e:?}"),
        }
        let mut f = Self {
            ui,
            overlay: Overlay::default(),
            scale: 1.,
            clock: Tick::Off,
            seek_watch: None,
            taskbar: taskbar::Taskbar::default(),
            hide: false,
            cursor_active: false,
            diagnostics,
            failed: false,
            loading_visible: false,
            last_speed: 100,
            click: None,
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
    /// Commit feedback before synchronous folder scanning and sibling discovery.
    /// Keep the previous playlist and session intact until validation succeeds.
    pub fn selection(
        &mut self,
        paths: Vec<PathBuf>,
        w: &Window,
        session: &mut Session,
    ) -> Result<Playlist> {
        let previous = (self.ui.stage, self.loading_visible);
        self.ui.dismiss();
        self.ui.stage = Stage::Loading;
        self.loading_visible = true;
        self.paint(w, session)?;
        let result = shell::media(paths);
        if result.is_err() {
            (self.ui.stage, self.loading_visible) = previous;
            self.paint(w, session)?;
        }
        result
    }
    pub fn start(&mut self, i: usize, w: &Window, selected: bool) -> Result<()> {
        self.loading_visible = selected;
        Self::cancel(w, CLICK);
        if selected {
            Self::cancel(w, SLOW);
        } else {
            w.timer(SLOW, 350)?;
        }
        let u = &mut self.ui;
        u.current = i;
        u.title = u.files[i].clone();
        u.stage = Stage::Loading;
        u.details = Details::default();
        u.section = Section::default();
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
            if let Some(position) = p.position() {
                u.details.position = position;
            }
        }
    }
    pub fn suppress(&mut self, w: &Window) {
        Self::cancel(w, SLOW);
        Self::cancel(w, CLOCK);
        Self::cancel(w, SEEK_TIMEOUT);
        self.seek_watch = None;
        self.clock = Tick::Off;
        // SAFETY: current window is still owned by the UI thread.
        let dpi = unsafe { GetDpiForWindow(w.hwnd) };
        self.taskbar.update(w.hwnd, &self.ui, dpi, self.diagnostics);
        self.loading_visible = false;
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
    fn wake(&mut self, w: &Window, shortcut: bool) {
        self.ui.show();
        if self.ui.fullscreen && shortcut && self.ui.a.get(Key::Visibility) == 0 {
            self.ui.visible = true;
        }
        if self.hide {
            Self::cancel(w, HIDE);
            self.hide = false
        }
    }
    pub fn paint(&mut self, w: &Window, session: &mut Session) -> Result<()> {
        let size = w.size()?;
        // SAFETY: synchronous DPI query on owned window.
        let dpi = unsafe { GetDpiForWindow(w.hwnd) };
        let u = &mut self.ui;
        // A demuxer can ignore an accepted seek. Bound the displayed override
        // even when paused, without polling or cancelling the engine request.
        let target = session.player.seek_target();
        if self.seek_watch.map(|(seconds, _)| seconds) != target {
            if target.is_some() {
                w.timer(SEEK_TIMEOUT, SEEK_TIMEOUT_MS)?;
            } else {
                Self::cancel(w, SEEK_TIMEOUT);
            }
            self.seek_watch = target.map(|seconds| (seconds, Instant::now()));
            u.details.seek_target = target;
        }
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
        if minimized || u.stage == Stage::Loading && !self.loading_visible {
            u.frame.panels.clear()
        } else {
            drawing::layout(u, width, height)
        }
        if self.cursor_active && (!u.fullscreen || u.controls() || minimized) {
            Self::cancel(w, CURSOR);
            self.cursor_active = false;
        }
        w.chrome(u, s, self.cursor_active)?;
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
        let result = self.overlay.render(&session.view, u, size, s);
        let delay = match result {
            Ok(v) => v,
            Err(e) => {
                eprintln!("event=overlay_retry error={e:?} fallback=translucent");
                self.overlay = Overlay::default();
                self.failed = true;
                u.policy.no_blur = true;
                drawing::layout(u, width, height);
                self.overlay.render(&session.view, u, size, s)?
            }
        };
        // One request per change, including a fresh session after device recovery.
        // A rejected position must not interrupt playback or retry on every progress tick.
        let position = u.subtitle_position(height);
        if !minimized && session.requested_sub_pos != position && !self.overlay.transport_exiting()
        {
            session.requested_sub_pos = position;
            if let Err(e) = session.player.set_subtitle_position(position) {
                eprintln!("event=subtitle_position_failed percent={position} error={e:?}");
            } else if self.diagnostics {
                eprintln!("event=subtitle_position percent={position}");
            }
        }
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
            "event=ui stage={:?} requested={} effective={:?} menu={:?} layout={} theme={} visible={} scale={} motion_ms={} focus={:?} volume={} muted={} timeline={:?}",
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
            u.muted,
            u.frame.node(Action::Seek).and_then(|n| match n.face {
                Face::Slider(f, ..) => Some(f),
                _ => None,
            })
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
        let keyboard = matches!(msg.message, WM_KEYDOWN | WM_SYSKEYDOWN | window::MEDIA);
        let s = self.scale;
        let point = (
            (msg.lParam.0 as i16) as f32 / s,
            ((msg.lParam.0 >> 16) as i16) as f32 / s,
        );
        let u = &mut self.ui;
        let menu = pop_menu(u);
        if matches!(menu, Menu::Record(..))
            && let Some(c) = keys::mouse(msg, false)
        {
            let pad = u.frame.hit(point) == Some(Action::Edit(Edit::Capture));
            if msg.message == WM_MOUSEWHEEL && u.focus == Some(Action::Edit(Edit::Capture)) || pad {
                u.capture(c);
                return Ok(Request::None);
            }
        }
        match msg.message {
            window::LOST => {
                Self::cancel(w, CLICK);
                self.click = None;
                if u.fullscreen {
                    u.pointer = (-1., -1.);
                    u.hover = None;
                    u.visible = false;
                }
                if matches!(menu, Menu::Record(..)) {
                    u.editor.captured = None;
                    u.focus = Some(Action::Edit(Edit::Capture))
                }
            }
            window::MEDIA if (11..=14).contains(&key) => {
                let c = Chord {
                    key: ["MediaNext", "MediaPrevious", "MediaStop", "MediaPlay"][key - 11],
                    mods: 0,
                    bar: false,
                };
                if matches!(menu, Menu::Record(..)) {
                    u.capture(c)
                } else {
                    action = u.route_input(c, false)
                }
            }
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
                self.loading_visible = true
            }
            WM_TIMER if key == SEEK_TIMEOUT => {
                let Some((_, since)) = self.seek_watch else {
                    return Ok(Request::Pass);
                };
                // A queued timer from an earlier release can outlive SetTimer.
                let elapsed = since.elapsed().as_millis();
                if elapsed < u128::from(SEEK_TIMEOUT_MS) {
                    w.timer(SEEK_TIMEOUT, SEEK_TIMEOUT_MS - elapsed as u32)?;
                    return Ok(Request::Pass);
                }
                Self::cancel(w, SEEK_TIMEOUT);
                u.details.seek_target = None;
                if let Some(position) = p.position() {
                    u.details.position = position;
                }
                eprintln!("level=warn event=seek_display_timeout");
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
            WM_TIMER if key == CURSOR => {
                Self::cancel(w, CURSOR);
                self.cursor_active = false;
                w.chrome(u, s, false)?;
                return Ok(Request::Pass);
            }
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
                    action = self.click.take().and_then(|c| u.route_input(c, false))
                }
            }
            WM_DROPFILES => return Ok(Request::Open(shell::dropped(HDROP(key as *mut _)))),
            WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_LBUTTONDBLCLK | WM_RBUTTONUP
            | WM_MBUTTONUP | WM_XBUTTONUP => {
                let down = matches!(msg.message, WM_LBUTTONDOWN | WM_LBUTTONDBLCLK);
                let mut hit = u.frame.hit(point);
                let crossed = u.crosses_transport(point);
                let moved = (point.0 - u.pointer.0).abs() + (point.1 - u.pointer.1).abs();
                if msg.message == WM_MOUSEMOVE
                    && !crossed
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
                if crossed {
                    // Hover takes over from a timed shortcut reveal until the pointer leaves.
                    u.visible = false;
                    // A press can arrive before the first move (e.g. coalesced mouse input).
                    if down && u.frame.panels.is_empty() && u.controls() {
                        let (width, height) = w.size()?;
                        drawing::layout(u, width as f32 / s, height as f32 / s);
                        hit = u.frame.hit(point);
                    }
                }
                let popup = u.frame.panels.iter().find(|p| p.kind == Kind::Popup);
                if msg.message != WM_MOUSEMOVE
                    && !u.dashboard()
                    && popup.is_some_and(|p| !p.bounds.contains(point))
                    && !u.pressed.is_some_and(Action::slider)
                {
                    if down || matches!(msg.message, WM_RBUTTONUP | WM_LBUTTONUP) {
                        u.dismiss();
                        if u.pressed.take().is_some() {
                            // SAFETY: only end a press captured by our own window.
                            unsafe {
                                if GetCapture() == w.hwnd {
                                    let _ = ReleaseCapture();
                                }
                            }
                            return Ok(Request::None);
                        }
                    }
                    // A fresh press belongs to the exposed control or video. Clicking
                    // the current menu's trigger only closes it.
                    if !down
                        || hit.and_then(Action::menu) == Some(menu)
                        || u.stage == Stage::Idle && hit == Some(Action::Open)
                    {
                        return Ok(Request::None);
                    }
                }
                let same_hit = hit == u.hover;
                u.hover = hit;
                if msg.message == WM_MOUSEMOVE {
                    if let Some(a) = u.pressed.filter(|a| a.slider()) {
                        self.slider(a, point.0, p, t, false)?
                    } else if u.fullscreen {
                        // Let the user aim for the bar without rebuilding it on video motion.
                        if u.playing() && !u.controls() && u.a.on(Key::Cursor) {
                            w.timer(CURSOR, (u.a.number(Key::Timeout) * 1000.) as u32)?;
                            if !self.cursor_active {
                                self.cursor_active = true;
                                w.chrome(u, s, true)?;
                            }
                        }
                        if !crossed && same_hit && hit != Some(Action::Seek) {
                            return Ok(Request::Pass);
                        }
                    } else if moved >= 2.
                        && (u.a.get(Key::Region) == 0
                            || point.1 > w.size()?.1 as f32 / s - 105.
                            || u.a.get(Key::Region) == 2 && point.1 < 50.)
                    {
                        let was = u.visible;
                        self.wake(w, false);
                        if same_hit && was == self.ui.visible && hit != Some(Action::Seek) {
                            if self.ui.playing() && self.ui.visible && !self.ui.pinned() {
                                w.timer(HIDE, (self.ui.a.number(Key::Timeout) * 1000.) as u32)?;
                                self.hide = true;
                            }
                            return Ok(Request::Pass);
                        }
                    }
                } else if matches!(msg.message, WM_RBUTTONUP | WM_MBUTTONUP | WM_XBUTTONUP) {
                    Self::cancel(w, CLICK);
                    if u.popup.is_some() || u.pressed.is_some() {
                        return Ok(Request::None);
                    }
                    let bar = u
                        .frame
                        .panels
                        .iter()
                        .any(|p| p.kind == Kind::Transport && p.bounds.contains(point));
                    action = keys::mouse(msg, bar).and_then(|c| u.route_input(c, false));
                    anchor = Some(Rect::new(point.0, point.1, 0., 0.))
                } else if msg.message == WM_LBUTTONDBLCLK
                    && hit.is_none()
                    && !u.frame.contains(point)
                    && u.playing()
                {
                    Self::cancel(w, CLICK);
                    action = keys::mouse(msg, false).and_then(|c| u.route_input(c, false));
                } else if down {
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
                    } else if u.playing() && !u.frame.contains(point) {
                        self.click =
                            keys::mouse(msg, false).filter(|&c| u.route_input(c, false).is_some());
                        if self.click.is_some() {
                            // SAFETY: read-only double-click interval.
                            w.timer(CLICK, unsafe { GetDoubleClickTime() })?
                        }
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
                if u.fullscreen {
                    u.visible = false;
                }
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
                } else if u.playing() && u.pressed.is_none() {
                    let mut xy = POINT {
                        x: msg.lParam.0 as i16 as i32,
                        y: (msg.lParam.0 >> 16) as i16 as i32,
                    };
                    // SAFETY: wheel messages carry screen coordinates, converted in owned storage.
                    unsafe {
                        windows::Win32::Graphics::Gdi::ScreenToClient(w.hwnd, &mut xy).ok()?;
                    }
                    let bar = u.frame.panels.iter().any(|p| {
                        p.kind == Kind::Transport
                            && p.bounds.contains((xy.x as f32 / s, xy.y as f32 / s))
                    });
                    action = keys::mouse(msg, bar).and_then(|c| u.route_input(c, false));
                }
            }
            WM_CHAR if u.text_entry() => {
                if let Some(c) = char::from_u32(key as u32) {
                    u.type_char(c)
                }
            }
            WM_KEYUP | WM_SYSKEYUP | WM_INPUTLANGCHANGE => return Ok(Request::Pass),
            WM_KEYDOWN | WM_SYSKEYDOWN => {
                let Some(mods) = keys::modifiers() else {
                    return Ok(Request::Pass);
                };
                let Some(key) = keys::key_name(key, msg.lParam.0) else {
                    return Ok(Request::Pass);
                };
                match u.key_down(
                    Chord {
                        key,
                        mods,
                        bar: false,
                    },
                    repeat,
                ) {
                    Route::Native => return Ok(Request::Pass),
                    Route::Recover => shell::save(&u.a)?,
                    Route::Handled => (),
                    Route::Activate(a, delta) => {
                        action = Some(a);
                        step = delta
                    }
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
                Action::Op(Op::LoadSub | Op::About)
                    | Action::Edit(Edit::Import | Edit::Export)
                    | Action::Open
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
            // Entering fullscreen and resuming playback should immediately clear the picture.
            self.wake(w, keyboard && a != Action::Button(Button::Play));
            if self.diagnostics {
                eprintln!("event=action id={a:?}");
                self.report()
            }
            return Ok(result);
        }
        Ok(Request::None)
    }
}
fn pop_menu(u: &Ui) -> Menu {
    u.popup.as_ref().map_or(Menu::More, |p| p.menu)
}
