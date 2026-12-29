//! Closed vocabulary for both local preferences and untrusted presets.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

macro_rules! choices {
    ($($id:ident: $page:ident, $label:literal, $default:expr, [$($item:literal),+];)+) => {
        #[derive(Debug,Clone,Copy,PartialEq,Eq,PartialOrd,Ord,Serialize,Deserialize)]
        #[serde(rename_all="kebab-case")]
        pub enum Key { $($id,)+ }
        impl Key {
            pub const ALL:&'static [Key]=&[$(Key::$id,)+];
            pub fn items(self)->&'static [&'static str]{match self {$(Key::$id=>&[$($item),+],)+}}
            pub fn page(self)->Page{match self {$(Key::$id=>Page::$page,)+}}
            pub fn label(self)->&'static str{match self {$(Key::$id=>$label,)+}}
            fn initial(self)->usize{match self {$(Key::$id=>$default,)+}}
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Appearance,
    Glass,
    Layout,
    Timeline,
    Behavior,
    Access,
    Input,
    Buttons,
    Presets,
}
impl Page {
    pub const ALL: [Self; 9] = [
        Self::Appearance,
        Self::Glass,
        Self::Layout,
        Self::Buttons,
        Self::Timeline,
        Self::Behavior,
        Self::Input,
        Self::Access,
        Self::Presets,
    ];
    pub fn title(self) -> &'static str {
        match self {
            Self::Appearance => "Appearance",
            Self::Glass => "Glass & shadow",
            Self::Layout => "Panel layout",
            Self::Timeline => "Timeline",
            Self::Behavior => "Window & visibility",
            Self::Access => "Motion & accessibility",
            Self::Input => "Keyboard shortcuts",
            Self::Buttons => "Arrange buttons",
            Self::Presets => "Presets",
        }
    }
}
choices! {
 Theme:Appearance,"Theme",0,["Dark","Light","OLED","System"];
 Accent:Appearance,"Accent",0,["Mint","Windows","Custom","Sky"];
 Material:Appearance,"Material",0,["Frosted","Liquid","Translucent","Solid"];
 Menu:Appearance,"Menu material",0,["Inherit","Frosted","Liquid","Translucent","Solid"];
 Font:Appearance,"Typeface",0,["Segoe UI Variable","Segoe UI","Arial","Calibri"];
 Text:Appearance,"Font size",1,["12","13","14","15","16"];
 Icons:Appearance,"Icon style",0,["Mixed","Outline","Filled"];
 Transparency:Glass,"Transparency",1,["Off","On"];
 Opacity:Glass,"Panel opacity",2,["60","68","76","84","92","100","48","24","28","32","36","40","44"];
 Blur:Glass,"Live blur",1,["Off","On"];
 Sigma:Glass,"Blur radius",2,["4","6","9","12","16","20"];
 Lens:Glass,"Liquid edge lens %",0,["0","1","2","3","4"];
 Rim:Glass,"Rim light",1,["Off","On"];
 Shadow:Glass,"Shadow",2,["0","10","20","30","40"];
 Border:Glass,"Border",1,["0","16","28","40","60"];
 Layout:Layout,"Layout",0,["Floating","Classic","Compact","Minimal","Wide"];
 Size:Layout,"Button size",1,["30","34","38","42","46"];
 Gap:Layout,"Button gap",1,["0","3","6","9","12"];
 Width:Layout,"Max width",3,["400","520","640","780","900","1100","Full"];
 Bottom:Layout,"Bottom inset",2,["0","10","18","28","40","64","96"];
 Radius:Layout,"Corner radius",3,["0","8","14","20","24","30"];
 Scale:Layout,"Window scale %",1,["85","100","110","125","150","175","200"];
 FullScale:Layout,"Fullscreen scale %",1,["85","100","110","125","150","175","200"];
 Clock:Timeline,"Time format",0,["Adaptive","H:MM:SS","Seconds"];
 Remaining:Timeline,"End time",0,["Total","Remaining"];
 Rail:Timeline,"Track height",1,["2","4","6","8"];
 Thumb:Timeline,"Handle size",1,["8","10","12","16"];
 Rounded:Timeline,"Track ends",1,["Square","Round"];
 Progress:Timeline,"Progress color",0,["Accent","Custom","Text"];
 Visibility:Behavior,"Playback bar",0,["Auto-hide","Always show","Hidden","Cinema"];
 Timeout:Behavior,"Hide delay (s)",1,["1","3","5","8","12","2"];
 Paused:Behavior,"Show on pause",1,["Off","On"];
 Cursor:Behavior,"Hide cursor",1,["Off","On"];
 Region:Behavior,"Wake controls",0,["Anywhere","Bottom","Edges"];
 Chrome:Behavior,"Title bar",0,["Native","Custom","Auto-hide"];
 Tips:Behavior,"Tooltips",1,["Off","On"];
 Hover:Behavior,"Hover feedback",1,["Off","On"];
 Motion:Access,"Animation",0,["System","Full","Reduced","Off"];
 Pace:Access,"Motion speed %",2,["50","75","100","125","150","200"];
 Reduce:Access,"Reduce transparency",0,["Off","On"];
 Contrast:Access,"Increase contrast",0,["Off","On"];
 Seek:Input,"Seek seconds",1,["2","5","10","15","30","60"];
 Click:Input,"Video click",0,["Play / pause","Show controls","None"];
 Double:Input,"Double-click",0,["Fullscreen","Play / pause","None"];
 Wheel:Input,"Mouse wheel",0,["Volume","Seek","None"];
 PlayKey:Input,"Play shortcut",0,["Space","K","P"];
 FullKey:Input,"Fullscreen key",0,["F","G","X"];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Button {
    Mute,
    Volume,
    Previous,
    Back,
    Play,
    Forward,
    Next,
    Audio,
    Subtitles,
    Speed,
    Playlist,
    Settings,
    Fullscreen,
    More,
}
impl Button {
    pub const ALL: [Self; 14] = [
        Self::Mute,
        Self::Volume,
        Self::Previous,
        Self::Back,
        Self::Play,
        Self::Forward,
        Self::Next,
        Self::Audio,
        Self::Subtitles,
        Self::Speed,
        Self::Playlist,
        Self::Settings,
        Self::Fullscreen,
        Self::More,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Mute => "Mute",
            Self::Volume => "Volume",
            Self::Previous => "Previous",
            Self::Back => "Seek back",
            Self::Play => "Play",
            Self::Forward => "Seek forward",
            Self::Next => "Next",
            Self::Audio => "Audio tracks",
            Self::Subtitles => "Subtitles",
            Self::Speed => "Playback speed",
            Self::Playlist => "Playlist",
            Self::Settings => "Settings",
            Self::Fullscreen => "Fullscreen",
            Self::More => "More actions",
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Appearance {
    pub version: u8,
    pub custom: u32,
    pub buttons: Vec<Button>,
    pub hidden: Vec<Button>,
    choices: BTreeMap<Key, usize>,
}
impl Default for Appearance {
    fn default() -> Self {
        Self {
            version: 1,
            custom: 0x8cbaff,
            buttons: Button::ALL.to_vec(),
            hidden: vec![],
            choices: BTreeMap::new(),
        }
    }
}
impl Appearance {
    /// New installs use the Liquid layout. Never reinterpret a saved version-1 preference.
    pub fn fresh() -> Self {
        let mut a = Self::default();
        a.set(Key::Material, 1);
        a.set(Key::Chrome, 1);
        a.set(Key::Layout, 4);
        a
    }
    pub fn liquid(&self) -> bool {
        self.get(Key::Material) == 1
    }
    pub fn wide(&self) -> bool {
        self.get(Key::Layout) == 4
    }
    pub(super) fn max_width(&self) -> f32 {
        self.value(Key::Width).parse().unwrap_or(f32::INFINITY)
    }
    fn fallback(&self, key: Key) -> usize {
        if !matches!(key, Key::Material | Key::Layout) && self.wide() {
            match key {
                Key::Width => return 6,
                Key::Radius => return 5,
                Key::Border => return 1,
                Key::Bottom => return 2,
                Key::Rail | Key::Progress => return 2,
                _ => {}
            }
        }
        if key != Key::Material && self.liquid() {
            match key {
                Key::Accent => 3,
                Key::Width => 5,
                Key::Opacity => 6,
                Key::Sigma => 3,
                Key::Radius => 4,
                Key::Border => 2,
                Key::Bottom => 3,
                Key::Timeout => 5,
                Key::Rail => 2,
                Key::Thumb => 2,
                _ => key.initial(),
            }
        } else {
            key.initial()
        }
    }
    pub(super) fn explicit(&self, k: Key) -> bool {
        self.choices.contains_key(&k)
    }
    pub fn get(&self, key: Key) -> usize {
        self.choices
            .get(&key)
            .copied()
            .unwrap_or_else(|| self.fallback(key))
    }
    pub fn value(&self, key: Key) -> &'static str {
        key.items()[self.get(key)]
    }
    pub fn number(&self, key: Key) -> f32 {
        self.value(key).parse().unwrap_or_default()
    }
    pub fn on(&self, key: Key) -> bool {
        self.get(key) != 0
    }
    pub fn set(&mut self, key: Key, index: usize) {
        if index < key.items().len() {
            self.choices.insert(key, index);
        }
    }
    pub fn step(&mut self, key: Key, delta: isize) {
        if matches!(key, Key::Opacity | Key::Timeout) {
            let stops = Self::stops(key);
            let current = stops
                .iter()
                .position(|v| *v == self.get(key))
                .unwrap_or_default();
            let next = (current as isize + delta).rem_euclid(stops.len() as isize) as usize;
            self.set(key, stops[next]);
            return;
        }
        self.set(
            key,
            (self.get(key) as isize + delta).rem_euclid(key.items().len() as isize) as usize,
        )
    }
    pub fn reset(&mut self, page: Page) {
        self.choices.retain(|k, _| k.page() != page);
        self.choices.extend(
            Self::fresh()
                .choices
                .into_iter()
                .filter(|(k, _)| k.page() == page),
        );
        if page == Page::Appearance {
            self.custom = Self::default().custom;
        }
        if page == Page::Buttons {
            self.buttons = Button::ALL.to_vec();
            self.hidden.clear();
        }
    }
    pub fn toggle(&mut self, b: Button) {
        if self.hidden.contains(&b) {
            self.hidden.retain(|x| *x != b)
        } else {
            self.hidden.push(b)
        }
    }
    pub fn shift(&mut self, b: Button, d: isize) {
        if let Some(i) = self.buttons.iter().position(|x| *x == b) {
            let j = i.saturating_add_signed(d).min(self.buttons.len() - 1);
            self.buttons.swap(i, j);
        }
    }
    pub fn encode(&self) -> Result<String, String> {
        toml::to_string_pretty(self).map_err(|e| e.to_string())
    }
    pub fn decode(s: &str) -> Result<Self, String> {
        if s.len() > 32768 || s.trim().is_empty() {
            return Err("Invalid preset size".into());
        }
        let mut a: Self = toml::from_str(s).map_err(|_| "Invalid appearance TOML")?;
        if a.version > 1
            || a.custom > 0xffffff
            || a.choices.iter().any(|(k, v)| *v >= k.items().len())
        {
            return Err("Unsupported appearance values".into());
        }
        for list in [&a.buttons, &a.hidden] {
            if list.len() > Button::ALL.len()
                || list.iter().enumerate().any(|(i, b)| list[..i].contains(b))
            {
                return Err("Invalid button order".into());
            }
        }
        // Earlier partial orders acquire newly available buttons at the end.
        for b in Button::ALL {
            if !a.buttons.contains(&b) {
                a.buttons.push(b)
            }
        }
        a.version = 1;
        Ok(a)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Material {
    Frosted,
    Liquid,
    Translucent,
    Solid,
}
#[derive(Clone, Copy, Default)]
pub struct Policy {
    pub light: bool,
    pub accent: Option<u32>,
    pub contrast: bool,
    pub reduce: bool,
    pub no_motion: bool,
    pub battery: bool,
    pub no_blur: bool,
    /// Windows high contrast background, text, highlight and highlight text.
    pub system_colors: Option<[u32; 4]>,
}
impl Policy {
    pub fn material(self, a: &Appearance, menu: bool) -> Material {
        use Key::*;
        if self.contrast
            || self.reduce
            || a.on(Contrast)
            || a.on(Reduce)
            || !a.on(Transparency)
            || a.number(Opacity) >= 100.
        {
            return self::Material::Solid;
        }
        let index = if menu && a.on(Menu) {
            a.get(Menu) - 1
        } else {
            a.get(Material)
        };
        match index {
            3 => self::Material::Solid,
            2 => self::Material::Translucent,
            _ if self.battery || self.no_blur || !a.on(Blur) => self::Material::Translucent,
            1 => self::Material::Liquid,
            _ => self::Material::Frosted,
        }
    }
    pub fn duration(self, a: &Appearance, ms: u32) -> u32 {
        if self.no_motion || self.contrast || a.get(Key::Motion) == 3 {
            return 0;
        }
        let base = if self.battery || a.get(Key::Motion) == 2 {
            ms.min(85)
        } else {
            ms
        };
        (base as f32 * 100. / a.number(Key::Pace)) as u32
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub bg: u32,
    pub surface: u32,
    pub raised: u32,
    pub text: u32,
    pub muted: u32,
    pub accent: u32,
    pub ink: u32,
    pub error: u32,
    pub focus: u32,
    pub hover: u32,
    pub pressed: u32,
    pub shadow: u32,
    pub disabled: u32,
    pub border: u32,
    pub selected: u32,
    pub warning: u32,
    pub success: u32,
    pub glass: u32,
    pub seek: u32,
    pub volume: u32,
}
impl Palette {
    pub fn new(a: &Appearance, p: Policy) -> Self {
        let light = a.get(Key::Theme) == 1 || a.get(Key::Theme) == 3 && p.light;
        let high = p.contrast || a.on(Key::Contrast);
        let mut accent = match a.get(Key::Accent) {
            1 => p.accent.unwrap_or(0x83eed4),
            2 => a.custom,
            3 => {
                if light {
                    0x086fbb
                } else {
                    0x6bc6ff
                }
            }
            _ if light => 0x006a60,
            _ => 0x83eed4,
        };
        let bright = |c: u32| ((c >> 16) * 299 + ((c >> 8) & 255) * 587 + (c & 255) * 114) / 1000;
        if high || (!light && bright(accent) < 85) || (light && bright(accent) > 182) {
            accent = if light { 0x005c70 } else { 0x83eed4 }
        }
        let ink = if bright(accent) > 145 {
            0x071717
        } else {
            0xffffff
        };
        let pick = |d, l| if light { l } else { d };
        let text = pick(0xffffff, 0x10131b);
        let bg = if a.get(Key::Theme) == 2 || high {
            pick(0, 0xffffff)
        } else {
            pick(0x0d1016, 0xeff2f7)
        };
        let [bg, text, accent, ink] = p
            .system_colors
            .filter(|_| p.contrast)
            .unwrap_or([bg, text, accent, ink]);
        let surface = if high { bg } else { pick(0x10141c, 0xfafcff) };
        Self {
            bg,
            surface,
            raised: if high { bg } else { pick(0x1b202a, 0xffffff) },
            text,
            muted: if high { text } else { pick(0xd2d8e3, 0x384357) },
            accent,
            ink,
            error: if high { text } else { pick(0xffadaa, 0xb62338) },
            warning: if high { text } else { pick(0xffd594, 0x774609) },
            success: if high { text } else { pick(0x8ee9bc, 0x006341) },
            disabled: if high { text } else { pick(0xb1bbce, 0x485465) },
            border: text,
            selected: if high { text } else { accent },
            glass: if a.liquid() && !high {
                pick(0x131f2e, 0xf4f8ff)
            } else {
                surface
            },
            seek: match a.get(Key::Progress) {
                _ if high => text,
                1 => a.custom,
                2 => text,
                _ => accent,
            },
            volume: if high || a.wide() { text } else { accent },
            focus: text,
            hover: text,
            pressed: accent,
            shadow: 0,
        }
    }
}
