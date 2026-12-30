//! Portable presentation model. All layout and input coordinates are logical units.
mod appearance;
mod editor;
mod navigation;
pub use navigation::*;
mod registry;
mod shortcuts;
pub use editor::*;
pub use registry::*;
pub use shortcuts::*;
mod layout;
mod liquid;
mod settings;
pub use settings::*;
mod menus;
pub use appearance::*;
pub use layout::*;
pub use menus::*;

#[derive(Default, Copy, Clone, Debug, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}
impl Rect {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self {
            x,
            y,
            w: w.max(0.),
            h: h.max(0.),
        }
    }
    pub fn contains(self, (x, y): (f32, f32)) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
    pub fn inset(self, d: f32) -> Self {
        Self::new(self.x + d, self.y + d, self.w - 2. * d, self.h - 2. * d)
    }
    pub fn fraction(self, x: f32) -> f32 {
        ((x - self.x) / self.w.max(1.)).clamp(0., 1.)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Idle,
    Loading,
    Playing,
    Paused,
    Error,
    Ended,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Op(Op),
    Edit(Edit),
    Button(Button),
    Seek,
    Open,
    Folder,
    Stop,
    Replay,
    Top,
    Info,
    Screenshot(bool),
    Menu(Menu),
    Parent,
    CloseMenu,
    Choice(Key),
    Choose(Key, usize),
    Switch(Key),
    Adjust(Key),
    Accent(u32),
    Color,
    Reset(Option<Page>),
    Toggle(Button),
    Shift(Button, isize),
    Item(usize),
    Save,
    Import,
    Export,
    Rename(usize),
    Delete(usize),
    Load(usize),
    Minimize,
    Maximize,
    Close,
}
impl From<Button> for Action {
    fn from(b: Button) -> Self {
        Self::Button(b)
    }
}
impl Action {
    pub fn slider(self) -> bool {
        matches!(
            self,
            Self::Seek | Self::Button(Button::Volume) | Self::Adjust(_)
        )
    }
}
#[derive(Default, Debug, Clone, PartialEq)]
pub struct Frame {
    pub panels: Vec<Panel>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Panel {
    pub bounds: Rect,
    pub kind: Kind,
    pub radius: f32,
    pub material: Material,
    pub nodes: Vec<Node>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Home,
    Transport,
    Popup,
    Tip,
    Title,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    pub rect: Rect,
    pub action: Option<Action>,
    pub label: String,
    pub face: Face,
    pub selected: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Face {
    /// The empty start surface accepts a click without drawing a button.
    OpenMedia,
    Text(f32, bool, bool),
    Chapter,
    Brand,
    Icon(char),
    Pill(bool),
    Slider(f32, Vec<f32>, Option<f32>),
    Row(String),
    Swatch(u32),
    Badge,
    Divider,
    Track,
    PlaylistIcon,
    Speed,
    CaptionLogo,
    Settings(Widget),
}
impl Panel {
    pub fn add(
        &mut self,
        rect: Rect,
        label: impl Into<String>,
        face: Face,
        action: Option<Action>,
    ) {
        self.nodes.push(Node {
            rect,
            label: label.into(),
            face,
            action,
            selected: false,
        });
    }
    pub fn text(&mut self, r: Rect, s: impl Into<String>, sz: f32, center: bool, bold: bool) {
        self.add(r, s, Face::Text(sz, center, bold), None)
    }
}
impl Frame {
    pub fn hit(&self, point: (f32, f32)) -> Option<Action> {
        self.panels
            .iter()
            .rev()
            .filter(|p| p.kind != Kind::Tip)
            .find(|p| p.bounds.contains(point))?
            .nodes
            .iter()
            .rev()
            .find(|n| n.rect.contains(point) && n.action.is_some())?
            .action
    }
    pub fn contains(&self, point: (f32, f32)) -> bool {
        self.panels
            .iter()
            .any(|p| p.kind != Kind::Tip && p.kind != Kind::Home && p.bounds.contains(point))
    }
    pub fn node(&self, action: Action) -> Option<&Node> {
        self.panels
            .iter()
            .rev()
            .flat_map(|p| &p.nodes)
            .find(|n| n.action == Some(action))
    }
    pub fn focusables(&self) -> impl Iterator<Item = &Node> {
        let modal = self.panels.iter().any(|p| p.kind == Kind::Popup);
        self.panels
            .iter()
            .filter(move |p| !modal || p.kind == Kind::Popup)
            .flat_map(|p| &p.nodes)
            .filter(|n| n.action.is_some())
    }
}
use crate::VideoInfo;
#[derive(Default, Clone, Debug)]
pub struct Details {
    pub video: VideoInfo,
    pub duration: f64,
    pub position: f64,
    /// Requested absolute time, separate from the last engine sample.
    pub seek_target: Option<f64>,
    pub buffered: Option<f64>,
    pub chapters: Vec<(f64, String)>,
    pub devices: Vec<(String, bool)>,
    pub audio: Vec<(i64, String, bool)>,
    pub subtitles: Vec<(i64, String, bool)>,
}
pub struct Ui {
    pub bindings: Shortcuts,
    pub editor: Editor,
    pub a: Appearance,
    pub policy: Policy,
    pub stage: Stage,
    pub title: String,
    pub error: String,
    pub volume: u8,
    pub muted: bool,
    pub speed: u16,
    subtitle_position: u8,
    pub fullscreen: bool,
    pub maximized: bool,
    pub top: bool,
    pub details: Details,
    pub section: Section,
    pub files: Vec<String>,
    pub current: usize,
    pub presets: Vec<String>,
    pub visible: bool,
    pub focus: Option<Action>,
    pub hover: Option<Action>,
    pub pressed: Option<Action>,
    pub pointer: (f32, f32),
    // Hover also covers the gap below the controls. Only panel nodes accept input.
    wake_strip: Rect,
    pub preview: Option<f32>,
    pub popup: Option<Popup>,
    pub frame: Frame,
}
impl Ui {
    pub fn new(a: Appearance, policy: Policy) -> Self {
        Self {
            bindings: Shortcuts::migrate(&a),
            editor: Editor::default(),
            a,
            policy,
            stage: Stage::Idle,
            title: String::new(),
            error: String::new(),
            volume: 100,
            muted: false,
            speed: 100,
            subtitle_position: 100,
            fullscreen: false,
            maximized: false,
            top: false,
            details: Details::default(),
            section: Section::default(),
            files: vec![],
            current: 0,
            presets: vec![],
            visible: true,
            focus: None,
            hover: None,
            pressed: None,
            pointer: (-1., -1.),
            wake_strip: Rect::default(),
            preview: None,
            popup: None,
            frame: Frame::default(),
        }
    }
    pub fn playing(&self) -> bool {
        matches!(self.stage, Stage::Playing | Stage::Paused)
    }
    /// Display time and fraction for the clock, chapter and playhead.
    fn timeline(&self) -> (f64, f32) {
        let d = &self.details;
        if let Some(fraction) = self.preview {
            return (f64::from(fraction) * d.duration, fraction);
        }
        let pos = d.seek_target.unwrap_or(d.position);
        let fraction = if d.duration > 0. {
            (pos / d.duration).clamp(0., 1.) as f32
        } else {
            0.
        };
        (pos, fraction)
    }
    pub fn show(&mut self) {
        self.visible = !self.fullscreen && self.a.get(Key::Visibility) < 2
    }
    /// A mode change invalidates window-relative pointer coordinates and any timed reveal.
    pub fn set_fullscreen(&mut self, full: bool) {
        self.fullscreen = full;
        self.pointer = (-1., -1.);
        self.hover = None;
        self.focus = None;
        self.show();
    }
    /// Bypass pointer jitter filtering even for a one-pixel crossing at the top edge.
    pub fn crosses_transport(&self, point: (f32, f32)) -> bool {
        self.fullscreen && self.wake_strip.contains(point) != self.wake_strip.contains(self.pointer)
    }
    /// Adjust the user's baseline, never the temporary bar clearance. Zero resets it.
    pub fn adjust_subtitle_position(&mut self, delta: i32) {
        self.subtitle_position = if delta == 0 {
            100
        } else {
            i32::from(self.subtitle_position)
                .saturating_add(delta)
                .clamp(0, 150) as u8
        };
    }
    /// Bound bottom-aligned subtitles by the displayed transport, in percent of viewport height.
    pub fn subtitle_position(&self, height: f32) -> u8 {
        if height > 0.
            && let Some(bar) = self.frame.panels.iter().find(|p| p.kind == Kind::Transport)
        {
            // Leave room for outlines and shadows. Round toward the top of the screen.
            let limit = ((bar.bounds.y - 10.) * 100. / height)
                .floor()
                .clamp(0., 100.);
            self.subtitle_position.min(limit as u8)
        } else {
            self.subtitle_position
        }
    }
    pub fn pinned(&self) -> bool {
        let hovering = if self.fullscreen {
            self.wake_strip.contains(self.pointer)
        } else {
            self.frame.contains(self.pointer)
        };
        self.popup.is_some()
            || self.pressed.is_some()
            || self.focus.is_some()
            || hovering
            || self.a.get(Key::Visibility) == 1
            || (self.stage == Stage::Paused && (self.fullscreen || self.a.on(Key::Paused)))
    }
    pub fn controls(&self) -> bool {
        self.playing()
            && (self.popup.is_some()
                // A popup can expose hidden controls. Keep the target until release.
                || self.pressed.is_some()
                || self.focus.is_some()
                || match self.a.get(Key::Visibility) {
                    1 => true,
                    0 => self.visible || self.pinned(),
                    _ => false,
                })
    }
    pub fn open(&mut self, menu: Menu, anchor: Rect, keyboard: bool) {
        let restore = self.popup.as_ref().map_or(self.focus, |p| p.restore);
        self.popup = Some(Popup {
            menu,
            anchor,
            restore,
            // Keep the playing item visible even when the list spans many pages.
            scroll: if menu == Menu::Playlist {
                self.current
            } else {
                0
            },
            keyboard,
            measured: None,
        });
        self.focus = (keyboard && menu == Menu::Playlist && self.current < self.files.len())
            .then_some(Action::Item(self.current));
        match menu {
            INPUT => self.focus = Some(Action::Edit(Edit::Search)),
            Menu::Record(i, k) => {
                self.editor.captured = None;
                self.editor.bar = k
                    .and_then(|j| self.bindings.keys(&ACTIONS[i]).get(j))
                    .is_some_and(|v| v.starts_with("Bar+"));
                self.focus = Some(Action::Edit(Edit::Capture))
            }
            Menu::Conflict(..) => self.focus = Some(Action::Parent),
            Menu::GoTo | Menu::Step(_) | Menu::Name => {
                self.editor.text.clear();
                self.focus = Some(Action::Edit(Edit::Field))
            }
            _ => (),
        }
        self.hover = None;
    }
    pub fn dismiss(&mut self) {
        if let Some(p) = self.popup.take() {
            self.focus = p.restore;
            self.hover = None;
            self.show()
        }
    }
    pub fn navigate(&mut self, reverse: bool) {
        if let Some(pop) = &self.popup
            && self.focus.is_some()
        {
            // Only count actual rows. Some menus have a header button, track pickers don't.
            let rows = self
                .frame
                .focusables()
                .filter(|n| matches!(n.face, Face::Row(_) | Face::Track));
            let mut visible = 0;
            let mut focused = None;
            for row in rows {
                if row.action == self.focus {
                    focused = Some(visible);
                }
                visible += 1;
            }
            let next = if reverse && focused == Some(0) {
                pop.scroll.checked_sub(1)
            } else if !reverse && focused.is_some_and(|i| i + 1 == visible) {
                Some(pop.scroll + visible)
            } else {
                None
            };
            if let Some(action) = next.and_then(|index| {
                if pop.menu == Menu::Playlist {
                    self.files.get(index).map(|_| Action::Item(index))
                } else {
                    self.menu_rows(pop.menu).1.get(index)?.2
                }
            }) {
                self.scroll(if reverse { -1 } else { 1 });
                self.focus = Some(action);
                return;
            }
        }
        let actions: Vec<_> = self.frame.focusables().filter_map(|n| n.action).collect();
        if actions.is_empty() {
            return;
        }
        let i = actions.iter().position(|a| Some(*a) == self.focus);
        let next = match (i, reverse) {
            (None, true) => actions.len() - 1,
            (None, false) => 0,
            (Some(i), true) => (i + actions.len() - 1) % actions.len(),
            (Some(i), false) => (i + 1) % actions.len(),
        };
        self.focus = Some(actions[next])
    }
}
pub fn time(seconds: f64, style: usize) -> String {
    let s = seconds.max(0.) as u64;
    if style == 2 {
        format!("{s}s")
    } else if s >= 3600 || style == 1 {
        format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    } else {
        format!("{}:{:02}", s / 60, s % 60)
    }
}
#[cfg(test)]
mod tests;

/// Elapsed-time ease-out with a deterministic immediate path for reduced effects.
pub fn ease(elapsed_ms: f32, duration_ms: u32) -> f32 {
    if duration_ms == 0 {
        return 1.;
    }
    1. - (1. - (elapsed_ms / duration_ms as f32).clamp(0., 1.)).powi(3)
}
