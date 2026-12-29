//! Validated local input. Portable key names are independent of platform scan codes.
use super::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const KEYS: &[&str] = &[
    "Space",
    "Enter",
    "Tab",
    "Backspace",
    "Left",
    "Right",
    "Up",
    "Down",
    "PageUp",
    "PageDown",
    "Home",
    "End",
    "Insert",
    "Delete",
    "Menu",
    "Pause",
    "ScrollLock",
    "CapsLock",
    "NumLock",
    "Comma",
    "Period",
    "Slash",
    "Backslash",
    "LeftBracket",
    "RightBracket",
    "Quote",
    "Semicolon",
    "Grave",
    "Minus",
    "Equal",
    "Oem102",
    "NumEnter",
    "NumDecimal",
    "NumDivide",
    "NumMultiply",
    "NumAdd",
    "NumSubtract",
    "MediaPlay",
    "MediaStop",
    "MediaPrevious",
    "MediaNext",
    "LeftClick",
    "DoubleClick",
    "RightClick",
    "MiddleClick",
    "X1",
    "X2",
    "WheelUp",
    "WheelDown",
    "A",
    "B",
    "C",
    "D",
    "E",
    "F",
    "G",
    "H",
    "I",
    "J",
    "K",
    "L",
    "M",
    "N",
    "O",
    "P",
    "Q",
    "R",
    "S",
    "T",
    "U",
    "V",
    "W",
    "X",
    "Y",
    "Z",
    "0",
    "1",
    "2",
    "3",
    "4",
    "5",
    "6",
    "7",
    "8",
    "9",
    "F1",
    "F2",
    "F3",
    "F4",
    "F5",
    "F6",
    "F7",
    "F8",
    "F9",
    "F10",
    "F11",
    "F12",
    "F13",
    "F14",
    "F15",
    "F16",
    "F17",
    "F18",
    "F19",
    "F20",
    "F21",
    "F22",
    "F23",
    "F24",
    "Num0",
    "Num1",
    "Num2",
    "Num3",
    "Num4",
    "Num5",
    "Num6",
    "Num7",
    "Num8",
    "Num9",
];
pub const CTRL: u8 = 1;
pub const SHIFT: u8 = 2;
pub const ALT: u8 = 4;
pub const WIN: u8 = 8;
const MODS: [(&str, u8); 4] = [("Ctrl", CTRL), ("Shift", SHIFT), ("Alt", ALT), ("Win", WIN)];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Chord {
    pub key: &'static str,
    pub mods: u8,
    pub bar: bool,
}
fn is_mouse_key(key: &str) -> bool {
    matches!(
        key,
        "LeftClick"
            | "DoubleClick"
            | "RightClick"
            | "MiddleClick"
            | "WheelUp"
            | "WheelDown"
            | "X1"
            | "X2"
    )
}
impl Chord {
    pub fn mouse(self) -> bool {
        is_mouse_key(self.key)
    }
    pub fn allowed(self) -> bool {
        !(self.key == "Escape"
            || self.bar && (!self.mouse() || matches!(self.key, "LeftClick" | "DoubleClick"))
            || self.mods & WIN != 0 && !self.mouse()
            || self.mods & ALT != 0 && matches!(self.key, "Tab" | "Space" | "F4")
            || matches!(self.mods, 0 | SHIFT) && self.key == "F9"
            || self.mods == (CTRL | ALT) && self.key == "Delete")
    }
    pub fn parse(raw: &str) -> Result<Self, String> {
        let mut parts = raw.rsplit('+').map(str::trim);
        let last = parts.next().unwrap_or_default();
        let key = KEYS
            .iter()
            .copied()
            .find(|k| k.eq_ignore_ascii_case(last))
            .ok_or("Unknown key")?;
        let mut c = Self {
            key,
            mods: 0,
            bar: false,
        };
        for p in parts {
            if p.eq_ignore_ascii_case("Bar") && !c.bar {
                c.bar = true;
                continue;
            }
            let bit = MODS
                .iter()
                .find(|(m, _)| m.eq_ignore_ascii_case(p))
                .ok_or("Unknown modifier")?
                .1;
            if c.mods & bit != 0 {
                return Err("Duplicate modifier".into());
            }
            c.mods |= bit;
        }
        c.allowed()
            .then_some(c)
            .ok_or_else(|| "Reserved combination".into())
    }
}
impl std::fmt::Display for Chord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.bar {
            write!(f, "Bar+")?
        }
        for (m, b) in MODS {
            if self.mods & b != 0 {
                write!(f, "{m}+")?
            }
        }
        f.write_str(self.key)
    }
}

pub const STEPS: [(&str, u16, u16); 10] = [
    ("Short seek · seconds", 5, 99),
    ("Medium seek · seconds", 30, 3600),
    ("Long seek · seconds", 60, 3600),
    ("Extended seek · seconds", 300, 3600),
    ("Volume · %", 5, 100),
    ("Speed · %", 10, 100),
    ("Subtitle delay · ms", 500, 10000),
    ("Audio delay · ms", 50, 10000),
    ("Subtitle position · %", 1, 50),
    ("Subtitle scale · %", 5, 100),
];
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    version: u8,
    pub steps: [u16; 10],
    pub repeat: bool,
    bindings: BTreeMap<String, Vec<String>>,
}
impl Default for Profile {
    fn default() -> Self {
        Self {
            version: 1,
            steps: STEPS.map(|s| s.1),
            repeat: true,
            bindings: BTreeMap::new(),
        }
    }
}
type Index = BTreeMap<Chord, &'static Definition>;
impl Profile {
    fn list(&mut self, d: &Definition) -> &mut Vec<String> {
        self.bindings.entry(d.id.into()).or_default()
    }
    fn compile(&mut self) -> Result<Index, String> {
        if self.version != 1
            || self
                .steps
                .iter()
                .zip(STEPS)
                .any(|(&n, (_, _, max))| n == 0 || n > max)
        {
            return Err("Invalid shortcut version or step".into());
        }
        let mut index = Index::new();
        for (id, keys) in &mut self.bindings {
            let d = ACTIONS
                .iter()
                .find(|d| d.id == id)
                .ok_or("Unknown shortcut action")?;
            if keys.len() > 16 {
                return Err("Limit of 16 shortcuts per action".into());
            }
            for key in keys {
                let c = Chord::parse(key)?;
                if let Some(other) = index.insert(c, d) {
                    return Err(format!(
                        "{c} conflicts between {} and {}. Remove the old binding first.",
                        other.name, d.name
                    ));
                }
                *key = c.to_string();
            }
        }
        // Missing actions are new. An explicit empty list is a permanent removal.
        for d in ACTIONS {
            if self.bindings.contains_key(d.id) {
                continue;
            }
            let list = self.list(d);
            for raw in d.defaults.split_whitespace() {
                let c = Chord::parse(raw)?;
                if let std::collections::btree_map::Entry::Vacant(e) = index.entry(c) {
                    e.insert(d);
                    list.push(c.to_string())
                }
            }
        }
        Ok(index)
    }
}

const FACTORY: &str = "PotPlayer compatible";
const CUSTOM: &str = "Custom";
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Store {
    version: u8,
    active: String,
    custom: Profile,
    named: BTreeMap<String, Profile>,
}
#[derive(Clone)]
pub struct Shortcuts {
    store: Store,
    profile: Profile,
    index: Index,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resolution {
    Check,
    Replace,
    Swap,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Context {
    Idle,
    Playback,
    Menu,
    Text,
    Recording,
    Slider,
}
impl Default for Shortcuts {
    fn default() -> Self {
        let mut profile = Profile::default();
        let index = profile.compile().expect("checked factory catalogue");
        Self {
            store: Store {
                version: 1,
                active: FACTORY.into(),
                custom: profile.clone(),
                named: BTreeMap::new(),
            },
            profile,
            index,
        }
    }
}
impl Shortcuts {
    pub fn migrate(a: &Appearance) -> Self {
        let mut s = Self::default();
        let mut p = s.profile.clone();
        let mut rebind = |id: &str, old: &str, new: &str| {
            for keys in p.bindings.values_mut() {
                keys.retain(|v| v != old && v != new)
            }
            if !new.is_empty() {
                p.bindings.entry(id.into()).or_default().push(new.into())
            }
        };
        if a.on(Key::PlayKey) {
            rebind("playback.toggle_pause", "Space", a.value(Key::PlayKey))
        }
        if a.explicit(Key::FullKey) {
            rebind("window.toggle_fullscreen", "Enter", a.value(Key::FullKey))
        }
        if a.on(Key::Click) {
            rebind(
                "ui.show",
                "LeftClick",
                if a.get(Key::Click) == 1 {
                    "LeftClick"
                } else {
                    ""
                },
            )
        }
        if a.on(Key::Double) {
            rebind(
                "playback.toggle_pause",
                "DoubleClick",
                if a.get(Key::Double) == 1 {
                    "DoubleClick"
                } else {
                    ""
                },
            )
        }
        if a.on(Key::Wheel) {
            for (key, id) in [
                ("WheelUp", "playback.seek_forward"),
                ("WheelDown", "playback.seek_backward"),
            ] {
                rebind(id, key, if a.get(Key::Wheel) == 1 { key } else { "" })
            }
        }
        if a.explicit(Key::Seek) {
            p.steps[0] = a.number(Key::Seek) as u16
        }
        if p != s.profile {
            s.update(p).expect("validated legacy choices")
        }
        s
    }
    pub fn decode(text: &str) -> Result<Self, String> {
        if text.len() > 524288 {
            return Err("Shortcut file too large".into());
        }
        let mut store: Store = toml::from_str(text).map_err(|_| "Malformed shortcut file")?;
        if store.version != 1 || store.named.len() > 32 {
            return Err("Invalid shortcut store".into());
        }
        store.custom.compile()?;
        for (name, p) in &mut store.named {
            validate_name(name)?;
            p.compile()?;
        }
        let active = store.active.clone();
        let mut s = Self {
            store,
            ..Self::default()
        };
        s.select(&active)?;
        Ok(s)
    }
    pub fn encode(&self) -> Result<String, String> {
        let data = toml::to_string(&self.store).map_err(|e| e.to_string())?;
        if data.len() > 524288 {
            return Err("Shortcut file too large".into());
        }
        Ok(data)
    }
    pub fn export(&self) -> Result<String, String> {
        toml::to_string(&self.profile).map_err(|e| e.to_string())
    }
    pub fn import(&mut self, name: &str, data: &str) -> Result<(), String> {
        if data.len() > 65536 {
            return Err("Preset too large".into());
        }
        let mut profile: Profile = toml::from_str(data).map_err(|_| "Malformed shortcut preset")?;
        profile.compile()?;
        self.save_named(name, profile)
    }
    pub fn save_as(&mut self, name: &str) -> Result<(), String> {
        self.save_named(name, self.profile.clone())
    }
    fn save_named(&mut self, name: &str, p: Profile) -> Result<(), String> {
        validate_name(name)?;
        if self.store.named.len() >= 32 || self.store.named.contains_key(name) {
            return Err("Choose an unused preset name (32 maximum)".into());
        }
        self.store.named.insert(name.into(), p);
        self.select(name)
    }
    pub fn names(&self) -> impl Iterator<Item = &str> {
        [FACTORY, CUSTOM]
            .into_iter()
            .chain(self.store.named.keys().map(String::as_str))
    }
    pub fn active(&self) -> &str {
        &self.store.active
    }
    pub fn select(&mut self, name: &str) -> Result<(), String> {
        let mut p = match name {
            FACTORY => Profile::default(),
            CUSTOM => self.store.custom.clone(),
            _ => self.store.named.get(name).ok_or("Missing preset")?.clone(),
        };
        self.index = p.compile()?;
        self.store.active = name.into();
        self.profile = p;
        Ok(())
    }
    pub fn profile(&self) -> &Profile {
        &self.profile
    }
    pub fn keys(&self, d: &Definition) -> &[String] {
        self.profile.bindings.get(d.id).map_or(&[], Vec::as_slice)
    }
    pub fn label(&self, action: Action) -> String {
        definition(action)
            .map(|d| {
                self.keys(d)
                    .iter()
                    .filter(|k| !is_mouse_key(k.rsplit('+').next().unwrap_or_default()))
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(" / ")
            })
            .unwrap_or_default()
    }
    pub fn owner(&self, c: Chord) -> Option<&'static Definition> {
        self.index.get(&c).copied()
    }
    pub fn route(
        &self,
        c: Chord,
        context: Context,
        repeat: bool,
        has_file: bool,
    ) -> Option<Action> {
        let d = self.owner(c)?;
        if !matches!(context, Context::Playback | Context::Idle)
            || repeat && (!d.continuous || !self.profile.repeat)
            || d.scope == Scope::Playback && context != Context::Playback
            || d.scope == Scope::File && !has_file
        {
            None
        } else {
            Some(d.action)
        }
    }
    fn update(&mut self, mut p: Profile) -> Result<(), String> {
        let index = p.compile()?;
        // Keep a previous custom setup when branching from a different preset.
        if self.active() != CUSTOM
            && self.store.custom != self.profile
            && self.store.custom != Self::default().profile
        {
            let name = (1..=32)
                .map(|n| format!("Previous custom {n}"))
                .find(|n| !self.store.named.contains_key(n))
                .ok_or("Preset storage full")?;
            if self.store.named.len() >= 32 {
                return Err("Preset storage full".into());
            }
            self.store.named.insert(name, self.store.custom.clone());
        }
        self.index = index;
        self.profile = p.clone();
        self.store.custom = p;
        self.store.active = CUSTOM.into();
        Ok(())
    }
    pub fn change(
        &mut self,
        d: &Definition,
        slot: Option<usize>,
        value: Option<Chord>,
        mode: Resolution,
    ) -> Result<(), String> {
        let mut p = self.profile.clone();
        let old = if let Some(i) = slot {
            Some(self.keys(d).get(i).ok_or("Stale binding")?.clone())
        } else {
            None
        };
        if let Some(c) = value {
            if !c.allowed() {
                return Err("Reserved shortcut".into());
            }
            if let Some(owner) = self.owner(c) {
                if owner.id == d.id {
                    return Ok(());
                }
                if mode == Resolution::Check {
                    return Err(format!("{c} already assigned to {}", owner.name));
                }
                let list = p.list(owner);
                list.retain(|k| k != &c.to_string());
                if mode == Resolution::Swap {
                    list.push(old.clone().ok_or("Select a binding to swap")?)
                }
            }
        }
        let list = p.list(d);
        if let Some(i) = slot {
            list.remove(i);
        }
        if let Some(c) = value {
            list.insert(slot.unwrap_or(list.len()), c.to_string())
        }
        self.update(p)
    }
    pub fn reset(&mut self, filter: impl Fn(&Definition) -> bool) -> Result<(), String> {
        let mut p = self.profile.clone();
        for d in ACTIONS.iter().filter(|d| filter(d)) {
            *p.list(d) = d.defaults.split_whitespace().map(str::to_owned).collect();
        }
        self.update(p)
    }
    pub fn step(&mut self, i: usize, n: u16) -> Result<(), String> {
        let mut p = self.profile.clone();
        *p.steps.get_mut(i).ok_or("Unknown step")? = n;
        self.update(p)
    }
    pub fn toggle_repeat(&mut self) -> Result<(), String> {
        let mut p = self.profile.clone();
        p.repeat = !p.repeat;
        self.update(p)
    }
    pub fn restore(&mut self) -> Result<(), String> {
        self.update(Profile::default())?;
        self.select(FACTORY)
    }
}
fn validate_name(name: &str) -> Result<(), String> {
    if name.trim().is_empty()
        || name.len() > 64
        || name.chars().any(char::is_control)
        || matches!(name, FACTORY | CUSTOM)
    {
        Err("Choose a short, unique preset name".into())
    } else {
        Ok(())
    }
}

#[cfg(test)]
#[path = "shortcut_tests.rs"]
mod tests;
