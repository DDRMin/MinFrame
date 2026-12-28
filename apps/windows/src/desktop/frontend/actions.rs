use super::*;
impl Frontend {
    pub(super) fn activate(
        &mut self,
        action: Action,
        anchor: Rect,
        keyboard: bool,
        step: isize,
        (w, p, t): (&Window, &mut Player, &mut Transport),
    ) -> Result<Request> {
        let u = &mut self.ui;
        let h = w.hwnd;
        let menu = pop_menu(u);
        let link = match action {
            Action::Menu(m) => Some(m),
            Action::Button(b) => match b {
                Button::Settings => Some(Menu::Category(Page::Appearance)),
                Button::More => Some(Menu::More),
                Button::Audio => Some(Menu::Audio),
                Button::Subtitles => Some(Menu::Subtitles),
                Button::Speed => Some(Menu::Speed),
                Button::Playlist => Some(Menu::Playlist),
                _ => None,
            },
            _ => None,
        };
        if let Some(m) = link {
            if m == Menu::Output {
                u.details.devices = p.outputs()
            }
            if m == Menu::Audio {
                u.details.audio = p.tracks(false)
            }
            if m == Menu::Subtitles {
                u.details.subtitles = p.tracks(true)
            }
            u.open(m, anchor, keyboard);
            return Ok(Request::None);
        }
        let old = u.a.clone();
        let mut request = Request::None;
        match action {
            Action::Choice(k) => u.a.step(k, step),
            Action::Reset(Some(page)) => u.a.reset(page),
            Action::Reset(None) => u.a = Appearance::fresh(),
            Action::Choose(k, v) => u.a.set(k, v),
            Action::Accent(rgb) => {
                u.a.custom = rgb;
                u.a.set(Key::Accent, 2)
            }
            Action::Switch(k) => u.a.switch(k),
            Action::Adjust(k) => u.a.step_slider(k, step),
            Action::Color => {
                if let Some(rgb) = shell::choose_color(h, u.a.custom) {
                    u.a.custom = rgb;
                    u.a.set(Key::Accent, 2)
                }
            }
            Action::Toggle(b) => u.a.toggle(b),
            Action::Shift(b, d) => {
                u.a.shift(b, d);
                u.open(Menu::Category(Page::Buttons), anchor, keyboard);
                u.focus = Some(Action::Menu(Menu::Edit(b)))
            }
            Action::Save
            | Action::Export
            | Action::Import
            | Action::Load(_)
            | Action::Rename(_)
            | Action::Delete(_) => {
                shell::preset(h, u, action)?;
                u.open(Menu::Category(Page::Presets), anchor, keyboard)
            }
            _ => {
                u.dismiss();
                match action {
                    Action::Open | Action::Folder => {
                        if let Some(path) = shell::pick(
                            h,
                            if action == Action::Folder {
                                shell::Purpose::Folder
                            } else {
                                shell::Purpose::Media
                            },
                            None,
                        )? {
                            request = Request::Open(shell::media(vec![path])?)
                        }
                    }
                    Action::Stop => request = Request::Stop,
                    Action::Replay => request = Request::Select(u.current),
                    Action::Screenshot(subtitles) => {
                        if let Some(path) = shell::pick(h, shell::Purpose::Frame, None)? {
                            p.screenshot(&path, subtitles)?;
                        }
                    }
                    Action::Info => {
                        p.describe();
                        p.sample();
                        self.report()
                    }
                    Action::Button(Button::Fullscreen) => request = Request::Toggle,
                    Action::Button(Button::Mute) => {
                        p.mute(!u.muted)?;
                        u.muted = !u.muted
                    }
                    Action::Button(Button::Play) if u.playing() => {
                        let pause = t.state != State::Paused;
                        p.send(Command::Pause(pause))?;
                        t.state.paused(pause);
                        u.stage = if pause { Stage::Paused } else { Stage::Playing };
                    }
                    Action::Button(b @ (Button::Back | Button::Forward)) => p.seek_interactive(
                        u.a.number(Key::Seek) as i32 * if b == Button::Back { -1 } else { 1 },
                    )?,
                    Action::Button(b @ (Button::Previous | Button::Next)) => {
                        let forward = b == Button::Next;
                        let chapter = if forward {
                            u.details
                                .chapters
                                .iter()
                                .find(|c| c.0 > u.details.position + 0.2)
                        } else {
                            u.details
                                .chapters
                                .iter()
                                .rev()
                                .find(|c| c.0 < u.details.position - 2.)
                        };
                        if let Some(c) = chapter {
                            p.seek_to(c.0)?
                        } else if u.files.len() > 1 {
                            request = Request::Select(
                                (u.current + if forward { 1 } else { u.files.len() - 1 })
                                    % u.files.len(),
                            )
                        } else {
                            p.seek_to(0.)?
                        }
                    }
                    Action::Item(i) => match menu {
                        Menu::Speed => {
                            if let Some(&speed) = SPEEDS.get(i) {
                                p.send(Command::Speed(speed))?;
                                t.speed = speed;
                                u.speed = speed
                            }
                        }
                        Menu::Audio | Menu::Subtitles => {
                            let sub = menu == Menu::Subtitles;
                            let list = if sub {
                                &u.details.subtitles
                            } else {
                                &u.details.audio
                            };
                            p.track(sub, list.get(i).map(|t| t.0))?
                        }
                        Menu::Output => {
                            if let Some((name, _)) = u.details.devices.get(i) {
                                p.select_output(i, name)?
                            }
                        }
                        Menu::Chapters => {
                            if let Some(c) = u.details.chapters.get(i) {
                                p.seek_to(c.0)?
                            }
                        }
                        Menu::Playlist => request = Request::Select(i),
                        _ => (),
                    },
                    Action::Top => {
                        // SAFETY: change only our own window's z-order.
                        unsafe {
                            SetWindowPos(
                                h,
                                Some(if u.top { HWND_NOTOPMOST } else { HWND_TOPMOST }),
                                0,
                                0,
                                0,
                                0,
                                SWP_NOSIZE | SWP_NOMOVE | SWP_NOACTIVATE,
                            )?
                        }
                        u.top = !u.top
                    }
                    Action::Close => request = Request::Quit,
                    Action::Minimize | Action::Maximize => {
                        // SAFETY: synchronous show operation on the owning thread.
                        unsafe {
                            let _ = ShowWindow(
                                h,
                                if action == Action::Minimize {
                                    SW_MINIMIZE
                                } else if IsZoomed(h).as_bool() {
                                    SW_RESTORE
                                } else {
                                    SW_MAXIMIZE
                                },
                            );
                        }
                    }
                    _ => (),
                }
                return Ok(request);
            }
        }
        if old != u.a {
            shell::save(&u.a)?
        }
        Ok(request)
    }
}
