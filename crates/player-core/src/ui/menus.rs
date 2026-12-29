use super::*;
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Menu {
    More,
    Bindings(usize),
    Record(usize, Option<usize>),
    Conflict(usize, Option<usize>),
    Categories,
    Profiles,
    Steps,
    Step(usize),
    Restore,
    Name,
    GoTo,
    Details,
    Summary,
    Section,
    System,
    Settings,
    Style,
    Category(Page),
    Speed,
    Audio,
    Output,
    Subtitles,
    Chapters,
    Playlist,
    Edit(Button),
    Preset(usize),
}
impl Action {
    /// Keep activation and the highlighted transport button in sync.
    pub fn menu(self) -> Option<Menu> {
        match self {
            Self::Menu(m) => Some(m),
            Self::Button(Button::Settings) => Some(Menu::Category(Page::Appearance)),
            Self::Button(Button::More) => Some(Menu::More),
            Self::Button(Button::Audio) => Some(Menu::Audio),
            Self::Button(Button::Subtitles) => Some(Menu::Subtitles),
            Self::Button(Button::Speed) => Some(Menu::Speed),
            Self::Button(Button::Playlist) => Some(Menu::Playlist),
            _ => None,
        }
    }
}
pub struct Popup {
    pub menu: Menu,
    pub anchor: Rect,
    pub restore: Option<Action>,
    pub scroll: usize,
    pub keyboard: bool,
    pub(super) measured: Option<PickerSize>,
}

pub(super) struct PickerSize {
    pub start: usize,
    pub count: usize,
    pub font: &'static str,
    pub size: f32,
    pub width: f32,
}
pub const SPEEDS: [u16; 9] = [25, 50, 75, 100, 125, 150, 200, 300, 400];
pub struct Row(pub String, pub String, pub Option<Action>, pub bool);
impl Row {
    pub(super) fn new(label: impl Into<String>, action: impl Into<Action>) -> Self {
        Self(label.into(), String::new(), Some(action.into()), false)
    }
    pub(super) fn mark(mut self, on: bool) -> Self {
        self.3 = on;
        self
    }
    pub(super) fn value(mut self, v: &str) -> Self {
        self.1 = v.into();
        self
    }
    pub(super) fn link(label: impl Into<String>, m: Menu) -> Self {
        Self::new(label, Action::Menu(m)).value("›")
    }
}
impl Ui {
    pub fn menu_rows(&self, menu: Menu) -> (&'static str, Vec<Row>) {
        let (title, rows, _) = self.menu_page(menu, 0, usize::MAX);
        (title, rows)
    }

    /// Return one page and the full row count. Clamp the last page to fill the available space.
    pub(super) fn menu_page(
        &self,
        menu: Menu,
        scroll: usize,
        capacity: usize,
    ) -> (&'static str, Vec<Row>, usize) {
        use Button::*;
        let a = &self.a;
        let mut rows = vec![];
        let title = match menu {
            Menu::More => {
                rows.push(Row::new("Open file", Action::Open));
                rows.push(Row::new("Open folder", Action::Folder));
                rows.push(Row::link("Settings", Menu::Settings));
                rows.push(Row::link("Appearance", Menu::Category(Page::Appearance)));
                if self.playing() {
                    rows.push(Row::new(
                        if self.stage == Stage::Paused {
                            "Play"
                        } else {
                            "Pause"
                        },
                        Play,
                    ));
                    rows.push(Row::new("Stop", Action::Stop));
                    for (name, m) in [
                        ("Speed", Menu::Speed),
                        ("Audio", Menu::Audio),
                        ("Audio output", Menu::Output),
                        ("Subtitles", Menu::Subtitles),
                        ("Chapters", Menu::Chapters),
                        ("Playlist", Menu::Playlist),
                    ] {
                        rows.push(Row::link(name, m))
                    }
                    for b in [Previous, Next, Back, Forward, Mute] {
                        rows.push(Row::new(
                            if b == Mute && self.muted {
                                "Unmute"
                            } else {
                                b.name()
                            },
                            b,
                        ))
                    }
                    rows.push(Row::new("Save video frame…", Action::Screenshot(false)));
                    rows.push(Row::new("Frame with subtitles…", Action::Screenshot(true)));
                    rows.push(Row::new("Playback diagnostics", Action::Info));
                    rows.push(Row::link("A–B repeat", Menu::Section));
                    rows.push(Row::new("Load subtitles…", Action::Op(Op::LoadSub)));
                    rows.push(Row::link("Go to time…", Menu::GoTo));
                }
                rows.push(Row::new("Always on top", Action::Top).mark(self.top));
                rows.push(Row::new("Fullscreen", Fullscreen).mark(self.fullscreen));
                rows.push(Row::new("Quit", Action::Close));
                "MinFrame"
            }
            Menu::Style => {
                return self.menu_page(Menu::Category(Page::Appearance), scroll, capacity);
            }
            Menu::Settings => {
                for p in Page::ALL {
                    rows.push(Row::link(p.title(), Menu::Category(p)))
                }
                rows.push(Row::new("Reset appearance defaults", Action::Reset(None)));
                "Settings"
            }
            INPUT
            | Menu::Bindings(_)
            | Menu::Record(..)
            | Menu::Conflict(..)
            | Menu::Categories
            | Menu::Profiles
            | Menu::Steps
            | Menu::Step(_)
            | Menu::Restore
            | Menu::Name
            | Menu::GoTo
            | Menu::Details
            | Menu::Section
            | Menu::Summary
            | Menu::System => self.editor_rows(menu, &mut rows),
            Menu::Category(page) => {
                for &k in Key::ALL.iter().filter(|k| k.page() == page) {
                    rows.push(Row::new(k.label(), Action::Choice(k)).value(a.value(k)));
                    if k == Key::Accent {
                        rows.push(
                            Row::new("Custom color", Action::Color)
                                .value(&format!("#{:06X}", a.custom)),
                        )
                    }
                }
                if page == Page::Buttons {
                    for &b in &a.buttons {
                        rows.push(Row::link(b.name(), Menu::Edit(b)).mark(!a.hidden.contains(&b)))
                    }
                }
                if page == Page::Presets {
                    rows.push(Row::new("Save current preset", Action::Save));
                    rows.push(Row::new("Import TOML…", Action::Import));
                    rows.push(Row::new("Export TOML…", Action::Export));
                    for (i, n) in self.presets.iter().enumerate() {
                        rows.push(Row::link(n, Menu::Preset(i)))
                    }
                } else {
                    rows.push(Row::new("Restore defaults", Action::Reset(Some(page))))
                }
                page.title()
            }
            Menu::Edit(b) => {
                rows.push(
                    Row::new("Show on panel", Action::Toggle(b)).mark(!a.hidden.contains(&b)),
                );
                if a.buttons.first() != Some(&b) {
                    rows.push(Row::new("Move earlier", Action::Shift(b, -1)))
                }
                if a.buttons.last() != Some(&b) {
                    rows.push(Row::new("Move later", Action::Shift(b, 1)))
                }
                b.name()
            }
            Menu::Preset(i) => {
                rows.push(Row::new("Apply", Action::Load(i)));
                rows.push(Row::new("Rename…", Action::Rename(i)));
                rows.push(Row::new("Delete…", Action::Delete(i)));
                "Preset"
            }
            Menu::Speed => {
                for (i, &s) in SPEEDS.iter().enumerate() {
                    rows.push(
                        Row::new(format!("{}×", s as f32 / 100.), Action::Item(i))
                            .mark(s == self.speed),
                    )
                }
                "Playback speed"
            }
            Menu::Audio | Menu::Subtitles => {
                let sub = menu == Menu::Subtitles;
                let tracks = if sub {
                    &self.details.subtitles
                } else {
                    &self.details.audio
                };
                if sub && !tracks.is_empty() {
                    rows.push(
                        Row::new("Off", Action::Item(usize::MAX)).mark(!tracks.iter().any(|t| t.2)),
                    )
                }
                for (i, t) in tracks.iter().enumerate() {
                    rows.push(Row::new(&t.1, Action::Item(i)).mark(t.2))
                }
                if !sub && a.liquid() {
                    rows.push(Row::link("Audio output…", Menu::Output))
                }
                if sub { "Subtitles" } else { "Audio Tracks" }
            }
            Menu::Output => {
                for (i, (name, on)) in self.details.devices.iter().enumerate() {
                    rows.push(Row::new(name, Action::Item(i)).mark(*on))
                }
                "Audio output"
            }
            Menu::Chapters => {
                let current = self
                    .details
                    .chapters
                    .iter()
                    .rposition(|c| c.0 <= self.details.position);
                for (i, c) in self.details.chapters.iter().enumerate() {
                    rows.push(
                        Row::new(&c.1, Action::Item(i))
                            .mark(current == Some(i))
                            .value(&time(c.0, 0)),
                    )
                }
                "Chapters"
            }
            Menu::Playlist => {
                // Avoid cloning thousands of offscreen filenames on progress ticks.
                let len = self.files.len();
                if len > 0 {
                    let start = scroll.min(len.saturating_sub(capacity));
                    let page = self
                        .files
                        .iter()
                        .enumerate()
                        .skip(start)
                        .take(capacity)
                        .map(|(i, name)| Row::new(name, Action::Item(i)).mark(self.current == i))
                        .collect();
                    return ("Playlist", page, len);
                }
                "Playlist"
            }
        };
        for row in &mut rows {
            if let Some(action) = row.2
                && (row.1.is_empty() || row.1 == "›")
            {
                let keys = self.bindings.label(action);
                if !keys.is_empty() {
                    row.1 = keys
                }
            }
        }
        if rows.is_empty() {
            rows.push(Row("None in this file".into(), String::new(), None, false))
        }
        let len = rows.len();
        let start = scroll.min(len.saturating_sub(capacity));
        rows.drain(..start);
        rows.truncate(capacity);
        (title, rows, len)
    }
}
impl Menu {
    pub fn parent(self) -> Option<Menu> {
        match self {
            Self::Record(i, _) | Self::Conflict(i, _) => Some(Self::Bindings(i)),
            Self::Bindings(_) | Self::Categories | Self::Steps | Self::Profiles | Self::Restore => {
                Some(INPUT)
            }
            Self::Step(_) => Some(Self::Steps),
            Self::Name => Some(Self::Profiles),
            Self::Style => Some(Self::Category(Page::Appearance)),
            Self::Category(_) => Some(Self::Settings),
            Self::Edit(_) => Some(Self::Category(Page::Buttons)),
            Self::Preset(_) => Some(Self::Category(Page::Presets)),
            _ => None,
        }
    }
}
