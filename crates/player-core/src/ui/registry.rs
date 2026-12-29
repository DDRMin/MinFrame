//! Closed catalogue. Bindings can select only existing typed UI commands.
use super::{Action, Button, Menu, Page};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    About,
    Section(SectionChange),
    Keyframe(bool),
    Speed(i16),
    Frame(bool),
    Chapter(bool),
    Seek(usize, bool),
    Start,
    Middle,
    NearEnd,
    File(bool),
    Volume(bool),
    Cycle(bool),
    Delay(bool, i32),
    Visibility,
    LoadSub,
    Position(i32),
    Font(i32),
    Size(i32),
    Focus,
    Reveal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    Any,
    Playback,
    File,
}

pub struct Definition {
    pub id: &'static str,
    pub name: &'static str,
    pub category: &'static str,
    pub scope: Scope,
    pub continuous: bool,
    pub action: Action,
    pub defaults: &'static str,
}
impl Definition {
    pub fn description(&self) -> String {
        let context = match self.scope {
            Scope::Any => "Idle and playback",
            Scope::Playback => "During playback",
            Scope::File => "With a current or previous file",
        };
        format!(
            "{} · {context} · {}",
            self.name,
            if self.continuous {
                "hold to repeat"
            } else {
                "press once"
            }
        )
    }
}

pub const CATEGORIES: &[&str] = &[
    "General",
    "Playback",
    "Seeking",
    "A–B repeat",
    "Playlist",
    "Audio",
    "Subtitles",
    "Window",
    "Video",
    "Screenshots",
    "Accessibility",
    "Appearance",
];

macro_rules! registry {
 ($($id:literal,$name:literal,$category:literal,$scope:ident,$repeat:literal,$action:expr,$defaults:literal;)+)=>{
 pub static ACTIONS:&[Definition]=&[$(Definition{id:$id,name:$name,category:$category,scope:Scope::$scope,continuous:$repeat,action:$action,defaults:$defaults},)+];
 }
}

registry! {
    "application.open_file", "Open file", "General", Any, false, Action::Open, "F3 Ctrl+O";
    "application.open_folder", "Open folder", "General", Any, false, Action::Folder, "F2";
    "application.open_settings", "Settings", "General", Any, false, Action::Menu(Menu::Settings), "F5";
    "application.shortcuts", "Keyboard shortcuts", "General", Any, false, Action::Menu(Menu::Category(Page::Input)), "";
    "application.menu", "More actions", "General", Any, false, Action::Menu(Menu::More), "Menu Shift+F10 RightClick Bar+RightClick";
    "application.about", "About MinFrame", "General", Any, false, Action::Op(Op::About), "F1";
    "application.reopen", "Reopen current or last file", "General", File, false, Action::Replay, "Ctrl+Y";
    "application.quit", "Quit MinFrame", "General", Any, false, Action::Close, "";
    "playback.toggle_pause", "Play or pause", "Playback", Playback, false, Action::Button(Button::Play), "Space MediaPlay LeftClick";
    "playback.stop", "Close media", "Playback", Playback, false, Action::Stop, "F4 MediaStop";
    "playback.speed_decrease", "Decrease speed", "Playback", Playback, true, Action::Op(Op::Speed(-1)), "X";
    "playback.speed_increase", "Increase speed", "Playback", Playback, true, Action::Op(Op::Speed(1)), "C";
    "playback.speed_reset", "Normal or last speed", "Playback", Playback, false, Action::Op(Op::Speed(0)), "Z";
    "playback.speed_menu", "Playback speed", "Playback", Playback, false, Action::Menu(Menu::Speed), "";
    "playback.frame_previous", "Previous frame", "Playback", Playback, true, Action::Op(Op::Frame(false)), "D";
    "playback.frame_next", "Next frame", "Playback", Playback, true, Action::Op(Op::Frame(true)), "F";
    "playback.chapters", "Select chapter", "Playback", Playback, false, Action::Menu(Menu::Chapters), "H";
    "playback.chapter_previous", "Previous chapter", "Playback", Playback, false, Action::Op(Op::Chapter(false)), "Shift+PageUp";
    "playback.chapter_next", "Next chapter", "Playback", Playback, false, Action::Op(Op::Chapter(true)), "Shift+PageDown";
    "playback.previous", "Previous chapter or file", "Playback", Playback, false, Action::Button(Button::Previous), "";
    "playback.next", "Next chapter or file", "Playback", Playback, false, Action::Button(Button::Next), "";
    "playback.seek_backward", "Seek backward", "Seeking", Playback, true, Action::Button(Button::Back), "Left";
    "playback.seek_forward", "Seek forward", "Seeking", Playback, true, Action::Button(Button::Forward), "Right";
    "playback.medium_backward", "Medium seek backward", "Seeking", Playback, true, Action::Op(Op::Seek(1,false)), "Ctrl+Left";
    "playback.medium_forward", "Medium seek forward", "Seeking", Playback, true, Action::Op(Op::Seek(1,true)), "Ctrl+Right";
    "playback.long_backward", "Long seek backward", "Seeking", Playback, true, Action::Op(Op::Seek(2,false)), "Shift+Left";
    "playback.long_forward", "Long seek forward", "Seeking", Playback, true, Action::Op(Op::Seek(2,true)), "Shift+Right";
    "playback.extended_backward", "Extended seek backward", "Seeking", Playback, true, Action::Op(Op::Seek(3,false)), "Ctrl+Alt+Left";
    "playback.extended_forward", "Extended seek forward", "Seeking", Playback, true, Action::Op(Op::Seek(3,true)), "Ctrl+Alt+Right";
    "playback.keyframe_backward","Seek to preceding keyframe","Seeking",Playback,true,Action::Op(Op::Keyframe(false)),"Ctrl+Shift+Left";
    "playback.keyframe_forward","Seek to following keyframe","Seeking",Playback,true,Action::Op(Op::Keyframe(true)),"Ctrl+Shift+Right";
    "playback.section","A–B repeat","A–B repeat",Playback,false,Action::Menu(Menu::Section),"B";
    "playback.set_a","Set point A","A–B repeat",Playback,false,Action::Op(Op::Section(SectionChange::Set(false))),"LeftBracket";
    "playback.set_b","Set point B","A–B repeat",Playback,false,Action::Op(Op::Section(SectionChange::Set(true))),"RightBracket";
    "playback.clear_a","Reset point A","A–B repeat",Playback,false,Action::Op(Op::Section(SectionChange::Clear(false))),"Shift+LeftBracket";
    "playback.clear_b","Reset point B","A–B repeat",Playback,false,Action::Op(Op::Section(SectionChange::Clear(true))),"Shift+RightBracket";
    "playback.a_earlier","Move A back 0.1 s","A–B repeat",Playback,true,Action::Op(Op::Section(SectionChange::Move(1,-1))),"Ctrl+LeftBracket";
    "playback.a_later","Move A forward 0.1 s","A–B repeat",Playback,true,Action::Op(Op::Section(SectionChange::Move(1,1))),"Alt+LeftBracket";
    "playback.b_earlier","Move B back 0.1 s","A–B repeat",Playback,true,Action::Op(Op::Section(SectionChange::Move(2,-1))),"Ctrl+RightBracket";
    "playback.b_later","Move B forward 0.1 s","A–B repeat",Playback,true,Action::Op(Op::Section(SectionChange::Move(2,1))),"Alt+RightBracket";
    "playback.ab_earlier","Move both back 0.1 s","A–B repeat",Playback,true,Action::Op(Op::Section(SectionChange::Move(3,-1))),"Ctrl+Alt+LeftBracket";
    "playback.ab_later","Move both forward 0.1 s","A–B repeat",Playback,true,Action::Op(Op::Section(SectionChange::Move(3,1))),"Ctrl+Alt+RightBracket";
    "playback.toggle_ab","Toggle A–B repeat","A–B repeat",Playback,false,Action::Op(Op::Section(SectionChange::Toggle)),"Backslash";
    "playback.beginning", "Go to start", "Seeking", Playback, false, Action::Op(Op::Start), "Backspace";
    "playback.middle", "Go to midpoint", "Seeking", Playback, false, Action::Op(Op::Middle), "Ctrl+Backspace";
    "playback.near_end", "30 seconds before end", "Seeking", Playback, false, Action::Op(Op::NearEnd), "Shift+Backspace";
    "playback.go_to", "Go to time", "Seeking", Playback, false, Action::Menu(Menu::GoTo), "G";
    "playlist.toggle", "Playlist", "Playlist", Playback, false, Action::Menu(Menu::Playlist), "F6";
    "playlist.previous", "Previous file", "Playlist", Playback, false, Action::Op(Op::File(false)), "PageUp MediaPrevious";
    "playlist.next", "Next file", "Playlist", Playback, false, Action::Op(Op::File(true)), "PageDown MediaNext";
    "audio.volume_increase", "Increase volume", "Audio", Playback, true, Action::Op(Op::Volume(true)), "Up WheelUp Bar+WheelUp";
    "audio.volume_decrease", "Decrease volume", "Audio", Playback, true, Action::Op(Op::Volume(false)), "Down WheelDown Bar+WheelDown";
    "audio.toggle_mute", "Mute or unmute", "Audio", Playback, false, Action::Button(Button::Mute), "M";
    "audio.select_track", "Select audio track", "Audio", Playback, false, Action::Menu(Menu::Audio), "A";
    "audio.output", "Audio output", "Audio", Playback, false, Action::Menu(Menu::Output), "";
    "audio.cycle", "Cycle audio tracks", "Audio", Playback, false, Action::Op(Op::Cycle(false)), "Alt+A";
    "audio.earlier", "Decrease audio delay", "Audio", Playback, true, Action::Op(Op::Delay(false,-1)), "Shift+Comma";
    "audio.later", "Increase audio delay", "Audio", Playback, true, Action::Op(Op::Delay(false,1)), "Shift+Period";
    "audio.reset", "Reset audio delay", "Audio", Playback, false, Action::Op(Op::Delay(false,0)), "Shift+Slash";
    "subtitle.select_track", "Select subtitles", "Subtitles", Playback, false, Action::Menu(Menu::Subtitles), "L";
    "subtitle.cycle_track", "Cycle subtitles", "Subtitles", Playback, false, Action::Op(Op::Cycle(true)), "Alt+L";
    "subtitle.toggle_visibility", "Show or hide subtitles", "Subtitles", Playback, false, Action::Op(Op::Visibility), "Alt+H";
    "subtitle.load", "Load local subtitles", "Subtitles", Playback, false, Action::Op(Op::LoadSub), "Alt+O";
    "subtitle.earlier", "Decrease subtitle delay", "Subtitles", Playback, true, Action::Op(Op::Delay(true,-1)), "Comma";
    "subtitle.later", "Increase subtitle delay", "Subtitles", Playback, true, Action::Op(Op::Delay(true,1)), "Period";
    "subtitle.large_earlier", "Decrease delay by 10 steps", "Subtitles", Playback, true, Action::Op(Op::Delay(true,-10)), "Ctrl+Comma";
    "subtitle.large_later", "Increase delay by 10 steps", "Subtitles", Playback, true, Action::Op(Op::Delay(true,10)), "Ctrl+Period";
    "subtitle.reset", "Reset subtitle delay", "Subtitles", Playback, false, Action::Op(Op::Delay(true,0)), "Slash";
    "subtitle.up", "Move subtitles up", "Subtitles", Playback, true, Action::Op(Op::Position(-1)), "Alt+Up";
    "subtitle.down", "Move subtitles down", "Subtitles", Playback, true, Action::Op(Op::Position(1)), "Alt+Down";
    "subtitle.default_position", "Reset subtitle position", "Subtitles", Playback, false, Action::Op(Op::Position(0)), "Alt+Home";
    "subtitle.larger", "Increase subtitle size", "Subtitles", Playback, true, Action::Op(Op::Font(1)), "Alt+PageUp";
    "subtitle.smaller", "Decrease subtitle size", "Subtitles", Playback, true, Action::Op(Op::Font(-1)), "Alt+PageDown";
    "window.toggle_fullscreen", "Toggle fullscreen", "Window", Any, false, Action::Button(Button::Fullscreen), "Enter Alt+Enter DoubleClick";
    "window.toggle_always_on_top", "Always on top", "Window", Any, false, Action::Top, "Ctrl+T";
    "window.minimize", "Minimize window", "Window", Any, false, Action::Minimize, "";
    "window.maximize", "Maximize or restore", "Window", Any, false, Action::Maximize, "6";
    "window.half", "Half video size", "Window", Playback, false, Action::Op(Op::Size(1)), "1";
    "window.actual", "Original video size", "Window", Playback, false, Action::Op(Op::Size(2)), "2";
    "window.large", "1.5× video size", "Window", Playback, false, Action::Op(Op::Size(3)), "3";
    "window.double", "Double video size", "Window", Playback, false, Action::Op(Op::Size(4)), "4";
    "video.info", "Playback information", "Video", Playback, false, Action::Menu(Menu::Details), "Tab";
    "video.summary", "Short playback information", "Video", Playback, false, Action::Menu(Menu::Summary), "Shift+Tab";
    "video.diagnostics", "Playback and system info", "Video", Playback, false, Action::Info, "Ctrl+F1";
    "video.save_frame", "Save video frame", "Screenshots", Playback, false, Action::Screenshot(false), "Ctrl+E";
    "video.save_subtitles", "Save frame with subtitles", "Screenshots", Playback, false, Action::Screenshot(true), "";
    "ui.focus", "Focus playback controls", "Accessibility", Any, false, Action::Op(Op::Focus), "";
    "ui.show", "Show controls", "Accessibility", Any, false, Action::Op(Op::Reveal), "";
    "ui.appearance", "Appearance", "Appearance", Any, false, Action::Menu(Menu::Category(Page::Appearance)), "";
    "ui.glass", "Glass and shadow", "Appearance", Any, false, Action::Menu(Menu::Category(Page::Glass)), "";
    "ui.layout", "Panel layout", "Appearance", Any, false, Action::Menu(Menu::Category(Page::Layout)), "";
    "ui.timeline", "Timeline", "Appearance", Any, false, Action::Menu(Menu::Category(Page::Timeline)), "";
    "ui.behavior", "Window and visibility", "Appearance", Any, false, Action::Menu(Menu::Category(Page::Behavior)), "";
    "ui.accessibility", "Motion and accessibility", "Appearance", Any, false, Action::Menu(Menu::Category(Page::Access)), "";
    "ui.buttons", "Arrange buttons", "Appearance", Any, false, Action::Menu(Menu::Category(Page::Buttons)), "";
    "ui.presets", "Appearance presets", "Appearance", Any, false, Action::Menu(Menu::Category(Page::Presets)), "";
}
pub fn definition(action: Action) -> Option<&'static Definition> {
    let canonical = action.menu().map(Action::Menu).unwrap_or(action);
    ACTIONS.iter().find(|d| d.action == canonical)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SectionChange {
    Set(bool),
    Clear(bool),
    Move(u8, i8),
    Toggle,
}
#[derive(Default, Clone, Copy, Debug)]
pub struct Section {
    points: [Option<f64>; 2],
    enabled: bool,
}
impl Section {
    pub fn active(self) -> Option<(f64, f64)> {
        self.enabled.then_some((self.points[0]?, self.points[1]?))
    }
    pub fn changed(
        mut self,
        change: SectionChange,
        position: Option<f64>,
        duration: f64,
    ) -> Result<Self, String> {
        match change {
            SectionChange::Set(end) => {
                self.points[usize::from(end)] = Some(position.ok_or("Position unavailable")?);
                self.enabled = true
            }
            SectionChange::Clear(end) => {
                self.points[usize::from(end)] = None;
                self.enabled = false
            }
            SectionChange::Move(mask, n) => {
                for (i, t) in self.points.iter_mut().enumerate() {
                    if mask & (1 << i) != 0 {
                        *t.as_mut().ok_or("Set the repeat point first")? += f64::from(n) / 10.
                    }
                }
            }
            SectionChange::Toggle => {
                if self.points.contains(&None) {
                    return Err("Set both repeat points first".into());
                }
                self.enabled = !self.enabled
            }
        }
        if self
            .points
            .iter()
            .flatten()
            .any(|&v| !v.is_finite() || v < 0. || duration > 0. && v > duration)
            || matches!(self.points,[Some(a),Some(b)] if a>=b)
        {
            return Err("Set A before B within this file".into());
        }
        Ok(self)
    }
}
