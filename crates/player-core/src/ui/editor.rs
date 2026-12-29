//! Shortcut pages share popup layout, hit testing, focus and UI Automation.
use super::*;
pub const INPUT: Menu = Menu::Category(Page::Input);
#[derive(Default)]
pub struct Editor {
    pub search: String,
    pub category: Option<usize>,
    pub text: String,
    pub captured: Option<Chord>,
    pub bar: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edit {
    Field,
    Search,
    Category(Option<usize>),
    Capture,
    Bar,
    Save(Resolution),
    Remove,
    Reset,
    ResetCategory,
    Restore,
    Preset(usize),
    Import,
    Export,
    Apply,
    Repeat,
}
impl Ui {
    pub fn text_entry(&self) -> bool {
        matches!(
            self.popup.as_ref().map(|p| p.menu),
            Some(Menu::GoTo | Menu::Name | Menu::Step(_))
        ) || self.focus == Some(Action::Edit(Edit::Search))
    }
    pub fn type_char(&mut self, c: char) {
        if !self.text_entry() {
            return;
        }
        let value = if self.focus == Some(Action::Edit(Edit::Search)) {
            &mut self.editor.search
        } else {
            &mut self.editor.text
        };
        if c == '\u{8}' {
            value.pop();
        } else if !c.is_control() && value.len() < 48 {
            value.push(c);
        }
    }
    pub fn capture(&mut self, mut c: Chord) {
        c.bar = c.mouse() && self.editor.bar;
        if c.allowed() {
            self.editor.captured = Some(c);
            self.focus = Some(Action::Edit(Edit::Save(Resolution::Check)));
            if let Some(p) = &mut self.popup {
                p.scroll = 0
            }
        }
    }
    pub fn assignment(&self) -> Option<(usize, Option<usize>)> {
        match self.popup.as_ref()?.menu {
            Menu::Bindings(i) => Some((i, None)),
            Menu::Record(i, k) | Menu::Conflict(i, k) => Some((i, k)),
            _ => None,
        }
    }
    pub(super) fn editor_rows(&self, menu: Menu, rows: &mut Vec<Row>) -> &'static str {
        use Edit::*;
        let edit = |name: &str, e| Row::new(name, Action::Edit(e));
        let s = &self.bindings;
        let state = &self.editor;
        match menu {
            INPUT => {
                rows.push(edit("Search actions or keys", Search).value(
                    if state.search.is_empty() {
                        "Type to filter"
                    } else {
                        &state.search
                    },
                ));
                rows.push(
                    Row::link("Category", Menu::Categories)
                        .value(state.category.map_or("All", |i| CATEGORIES[i])),
                );
                rows.push(Row::link("Preset", Menu::Profiles).value(s.active()));
                rows.push(Row::link("Increments and repeat", Menu::Steps));
                if state.category.is_some() {
                    rows.push(edit("Reset category", ResetCategory))
                }
                rows.push(Row::link("Restore all shortcuts…", Menu::Restore));
                let query = state.search.to_ascii_lowercase();
                let start = rows.len();
                for (i, d) in ACTIONS.iter().enumerate() {
                    if state.category.is_some_and(|j| CATEGORIES[j] != d.category) {
                        continue;
                    }
                    let keys = s.keys(d);
                    if !query.is_empty()
                        && !d.name.to_ascii_lowercase().contains(&query)
                        && !d.id.contains(&query)
                        && !keys.iter().any(|k| k.to_ascii_lowercase().contains(&query))
                    {
                        continue;
                    }
                    let summary = if keys.is_empty() {
                        "Unassigned".into()
                    } else {
                        let summary = keys.join(" / ");
                        if summary.len() > 26 {
                            format!("{}  (+{})", keys[0], keys.len() - 1)
                        } else {
                            summary
                        }
                    };
                    rows.push(Row::link(d.name, Menu::Bindings(i)).value(&summary))
                }
                if rows.len() == start {
                    rows.push(Row(
                        "No matching actions".into(),
                        String::new(),
                        None,
                        false,
                    ))
                }
                "Keyboard shortcuts"
            }
            Menu::Categories => {
                rows.push(edit("All actions", Category(None)).mark(state.category.is_none()));
                for (i, cat) in CATEGORIES.iter().enumerate() {
                    rows.push(edit(cat, Category(Some(i))).mark(state.category == Some(i)))
                }
                "Filter by category"
            }
            Menu::Profiles => {
                rows.push(Row::link("Save as named preset", Menu::Name));
                rows.push(edit("Import TOML…", Import));
                rows.push(edit("Export TOML…", Export));
                for (i, name) in s.names().enumerate() {
                    rows.push(edit(name, Preset(i)).mark(s.active() == name))
                }
                "Shortcut presets"
            }
            Menu::Restore => {
                rows.push(edit("Restore all bindings and increments", Restore));
                rows.push(Row::link("Cancel", INPUT));
                "Replace Custom with defaults?"
            }
            Menu::Steps => {
                rows.push(edit("Hold to repeat increments", Repeat).mark(s.profile().repeat));
                for (i, (name, _, _)) in STEPS.iter().enumerate() {
                    rows.push(
                        Row::link(*name, Menu::Step(i)).value(&s.profile().steps[i].to_string()),
                    )
                }
                "Increments"
            }
            Menu::Bindings(i) => {
                let d = &ACTIONS[i];
                rows.push(Row::link("Add shortcut", Menu::Record(i, None)).value("+"));
                for (j, key) in s.keys(d).iter().enumerate() {
                    rows.push(Row::link(key, Menu::Record(i, Some(j))).value("Edit / remove"))
                }
                rows.push(edit("Reset to default", Reset).value(d.defaults));
                rows.push(Row::link("Back to actions", INPUT));
                rows.push(Row(d.description(), String::new(), None, false));
                d.name
            }
            Menu::Record(i, k) => {
                let d = &ACTIONS[i];
                let v = state
                    .captured
                    .map(|c| c.to_string().replace('+', " + "))
                    .unwrap_or_else(|| "Press keys or click here".into());
                rows.push(edit(&v, Capture).value("Record"));
                rows.push(edit("Save", Save(Resolution::Check)).value(d.name));
                rows.push(Row::link("Cancel", Menu::Bindings(i)));
                if k.is_some() {
                    rows.push(edit("Clear this shortcut", Remove))
                }
                rows.push(edit("Reset default", Reset).value(d.defaults));
                rows.push(edit("Mouse target", Bar).value(if state.bar {
                    "Control bar"
                } else {
                    "Video surface"
                }));
                "Record shortcut"
            }
            Menu::Conflict(i, k) => {
                if let Some(c) = state.captured
                    && let Some(other) = s.owner(c)
                {
                    let context = if c.bar {
                        "Control bar"
                    } else if c.mouse() {
                        "Video surface"
                    } else if other.scope == Scope::Playback || ACTIONS[i].scope == Scope::Playback
                    {
                        "Playback and fullscreen"
                    } else {
                        "Idle and playback"
                    };
                    rows.push(
                        edit(
                            &format!("Replace {}", other.name),
                            Save(Resolution::Replace),
                        )
                        .value(&c.to_string()),
                    );
                    rows.push(Row(
                        format!("For {}", ACTIONS[i].name),
                        context.into(),
                        None,
                        false,
                    ));
                    if k.is_some() {
                        rows.push(edit("Swap bindings", Save(Resolution::Swap)))
                    }
                    rows.push(Row::link("Record another", Menu::Record(i, k)));
                }
                rows.push(Row::link("Cancel", Menu::Bindings(i)));
                "Shortcut already assigned"
            }
            Menu::GoTo | Menu::Name | Menu::Step(_) => {
                let (title, hint) = match menu {
                    Menu::Name => ("Save shortcut preset", "Type a name".to_string()),
                    Menu::Step(i) => (STEPS[i].0, format!("Type 1 – {}", STEPS[i].2)),
                    _ => ("Go to time", "Seconds or hh:mm:ss".into()),
                };
                rows.push(edit(&hint, Field).value(&format!("{}│", state.text)));
                rows.push(edit("Apply", Apply));
                title
            }
            Menu::Section => {
                for d in ACTIONS
                    .iter()
                    .filter(|d| matches!(d.action, Action::Op(Op::Section(_))))
                {
                    rows.push(Row::new(d.name, d.action))
                }
                "A–B repeat"
            }
            Menu::Details | Menu::Summary | Menu::System => {
                let v = &self.details.video;
                let mut line = |name: &str, value: String| {
                    rows.push(Row::new(name, Action::Item(rows.len())).value(&value))
                };
                line(
                    "Time",
                    format!(
                        "{} / {}",
                        time(self.details.position, 0),
                        time(self.details.duration, 0)
                    ),
                );
                line("Video", format!("{} × {} · {}", v.width, v.height, v.codec));
                if menu != Menu::Summary {
                    line("Playback rate", format!("{}×", self.speed as f32 / 100.));
                    line(
                        "Frame rate",
                        v.fps
                            .map_or_else(|| "Unknown".into(), |f| format!("{f:.3} fps")),
                    );
                    line("Transfer", v.transfer.clone());
                    line(
                        "Depth",
                        v.depth
                            .map_or_else(|| "Unknown".into(), |b| format!("{b} bit")),
                    );
                }
                if let Some((a, b)) = self.section.active() {
                    line("A–B repeat", format!("{a:.1} – {b:.1} s"))
                }
                if menu == Menu::System {
                    line("System", self.editor.text.clone())
                }
                "Playback information"
            }
            _ => "Settings",
        }
    }
}
/// Interpret plain seconds or a timestamp, rejecting invalid components.
pub fn timestamp(text: &str) -> Result<f64, String> {
    let mut t = 0.;
    for (i, part) in text.split(':').enumerate() {
        let v = part
            .parse::<f64>()
            .map_err(|_| "Enter seconds or hh:mm:ss")?;
        if i >= 3 || !v.is_finite() || v < 0. || i > 0 && v >= 60. {
            return Err("Invalid time".into());
        }
        t = t * 60. + v;
    }
    if t > 1e9 {
        return Err("Time too large".into());
    }
    Ok(t)
}
