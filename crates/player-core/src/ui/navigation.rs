//! Local focus takes precedence over the playback keymap, including while fullscreen.
use super::*;

#[derive(Debug, PartialEq, Eq)]
pub enum Route {
    /// Leave text translation and system accelerators to the platform.
    Native,
    Handled,
    Recover,
    Activate(Action, isize),
}
impl Route {
    fn run(a: Action) -> Self {
        Self::Activate(a, 1)
    }
}

impl Ui {
    pub fn route_input(&self, c: Chord, repeat: bool) -> Option<Action> {
        let context = if self.pressed.is_some_and(Action::slider) {
            Context::Slider
        } else if self.text_entry() {
            Context::Text
        } else if self
            .popup
            .as_ref()
            .is_some_and(|p| matches!(p.menu, Menu::Record(..)))
        {
            Context::Recording
        } else if self.popup.is_some() {
            Context::Menu
        } else if self.playing() {
            Context::Playback
        } else {
            Context::Idle
        };
        self.bindings
            .route(c, context, repeat, !self.files.is_empty())
    }
    pub fn key_down(&mut self, c: Chord, repeat: bool) -> Route {
        let key = c.key;
        let plain = c.mods == 0;
        let shift = c.mods == SHIFT;
        let menu = self.popup.as_ref().map(|p| p.menu);
        if plain && key == "Escape" {
            if !repeat {
                if matches!(
                    menu,
                    Some(Menu::Record(..) | Menu::Conflict(..) | Menu::Step(_) | Menu::Name)
                ) {
                    return Route::run(Action::Parent);
                } else if menu.is_some() {
                    self.dismiss()
                } else if self.focus.is_some() {
                    self.focus = None
                } else if self.fullscreen {
                    return Route::run(Button::Fullscreen.into());
                }
            }
            return Route::Handled;
        }
        if self.pressed.is_some_and(Action::slider) {
            return Route::Handled;
        }
        if key == "F9" && (plain || shift) {
            if repeat || matches!(menu, Some(Menu::Record(..))) {
                return Route::Handled;
            }
            if shift {
                return Route::run(Action::Menu(INPUT));
            }
            self.dismiss();
            self.a.set(Key::Visibility, 0);
            self.show();
            self.focus = self.playing().then_some(Button::Play.into());
            return Route::Recover;
        }
        if !c.allowed() {
            return Route::Native;
        }
        if matches!(menu, Some(Menu::Record(..))) && self.focus == Some(Action::Edit(Edit::Capture))
        {
            if !repeat {
                self.capture(c)
            }
            return Route::Handled;
        }
        if self.text_entry() && !matches!(key, "Tab" | "Enter" | "NumEnter" | "Up" | "Down") {
            return Route::Native;
        }
        let focus_tab = key == "Tab"
            && (plain || shift)
            && (menu.is_some() || self.focus.is_some() || !self.playing());
        if focus_tab || menu.is_some() && plain && matches!(key, "Up" | "Down") {
            self.show();
            self.navigate(if focus_tab { shift } else { key == "Up" });
            return Route::Handled;
        }
        if plain
            && matches!(key, "Enter" | "NumEnter" | "Space")
            && let Some(a) = self.focus
        {
            return if repeat || a.slider() {
                Route::Handled
            } else {
                Route::run(a)
            };
        }
        if let Some(m) = menu {
            return self.menu_key(m, c, repeat);
        }
        if plain && matches!(key, "Left" | "Right") && self.focus.is_some_and(Action::slider) {
            if repeat && !self.bindings.profile().repeat {
                return Route::Handled;
            }
            let forward = key == "Right";
            return Route::run(if self.focus == Some(Action::Seek) {
                if forward {
                    Button::Forward
                } else {
                    Button::Back
                }
                .into()
            } else {
                Action::Op(Op::Volume(forward))
            });
        }
        if let Some(a) = self.route_input(c, repeat) {
            Route::run(a)
        } else if self.bindings.owner(c).is_some() || key.starts_with("Media") {
            Route::Handled
        } else {
            Route::Native
        }
    }
    fn menu_key(&mut self, menu: Menu, c: Chord, repeat: bool) -> Route {
        if !repeat
            && self
                .bindings
                .owner(c)
                .is_some_and(|d| d.action.menu() == Some(menu))
            && matches!(
                menu,
                Menu::Playlist
                    | Menu::Details
                    | Menu::Summary
                    | Menu::Audio
                    | Menu::Subtitles
                    | Menu::Chapters
                    | Menu::Settings
            )
        {
            self.dismiss();
            return Route::Handled;
        }
        if c.mods != 0 {
            return Route::Handled;
        }
        if c.key == "Delete"
            && !repeat
            && let Some(Action::Menu(Menu::Record(i, Some(j)))) = self.focus
        {
            self.open(Menu::Record(i, Some(j)), Rect::default(), true);
            return Route::run(Action::Edit(Edit::Remove));
        }
        if !matches!(c.key, "Left" | "Right") {
            return Route::Handled;
        }
        let step = if c.key == "Left" { -1 } else { 1 };
        match self.focus {
            Some(Action::Choose(k, i)) => {
                // Follow card order, which differs from the on-disk indices.
                let values: Vec<_> = self
                    .frame
                    .focusables()
                    .filter_map(|n| match n.action {
                        Some(Action::Choose(key, value)) if key == k => Some(value),
                        _ => None,
                    })
                    .collect();
                if let Some(pos) = values.iter().position(|v| *v == i) {
                    let next = (pos as isize + step).rem_euclid(values.len() as isize) as usize;
                    let a = Action::Choose(k, values[next]);
                    self.focus = Some(a);
                    return Route::run(a);
                }
            }
            Some(a @ (Action::Choice(_) | Action::Adjust(_))) => return Route::Activate(a, step),
            _ if step < 0 && menu.parent().is_some() => return Route::run(Action::Parent),
            Some(a @ Action::Menu(_)) if step > 0 => return Route::run(a),
            _ => (),
        }
        Route::Handled
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn focus_before_transport() {
        let mut u = Ui::new(Appearance::fresh(), Policy::default());
        u.stage = Stage::Playing;
        u.fullscreen = true;
        let esc = Chord {
            key: "Escape",
            mods: 0,
            bar: false,
        };
        let tab = Chord::parse("Tab").unwrap();
        assert_eq!(
            u.key_down(tab, false),
            Route::run(Action::Menu(Menu::Details))
        );
        u.open(INPUT, Rect::default(), true);
        u.layout(900., 500.);
        assert_eq!(u.key_down(Chord::parse("M").unwrap(), false), Route::Native);
        u.type_char('m');
        assert_eq!(u.editor.search, "m");
        assert_eq!(u.key_down(tab, false), Route::Handled);
        assert_eq!(u.focus, Some(Action::Menu(Menu::Categories)));
        u.open(Menu::Record(0, None), Rect::default(), true);
        assert_eq!(u.key_down(tab, false), Route::Handled);
        assert_eq!(u.editor.captured, Some(tab));
        assert_eq!(u.key_down(esc, false), Route::run(Action::Parent));
        u.open(Menu::Playlist, Rect::default(), true);
        assert_eq!(u.key_down(esc, false), Route::Handled);
        assert_eq!(
            u.key_down(esc, false),
            Route::run(Button::Fullscreen.into())
        );
    }
}
