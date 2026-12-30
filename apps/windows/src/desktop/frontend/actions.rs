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
        if let Action::Edit(edit) = action {
            return self.edit(edit, w, p);
        }
        let u = &mut self.ui;
        let h = w.hwnd;
        let menu = pop_menu(u);
        if let Some(m) = if action == Action::Parent {
            menu.parent()
        } else {
            action.menu()
        } {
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
                    Action::Op(op) => return self.operation(op, w, p, t),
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
                        u.editor.text = format!(
                            "Windows x64 · {} logical CPUs",
                            std::thread::available_parallelism().map_or(1, usize::from)
                        );
                        u.open(Menu::System, anchor, keyboard);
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
                        // A hidden transport may last have sampled a full percentage point ago.
                        if pause && let Some(position) = p.position() {
                            u.details.position = position;
                        }
                        u.stage = if pause { Stage::Paused } else { Stage::Playing };
                    }
                    Action::Button(b @ (Button::Back | Button::Forward)) => {
                        return self.operation(Op::Seek(0, b == Button::Forward), w, p, t);
                    }
                    Action::Button(b @ (Button::Previous | Button::Next)) => {
                        let forward = b == Button::Next;
                        if let Some(target) = chapter(u, p, forward, 2.) {
                            p.seek_to(target)?
                        } else if u.files.len() > 1 {
                            return self.operation(Op::File(forward), w, p, t);
                        } else {
                            p.seek_to(0.)?
                        }
                    }
                    Action::Item(i) => match menu {
                        Menu::Speed => {
                            if let Some(&speed) = SPEEDS.get(i) {
                                self.set_speed(speed, p, t)?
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

fn chapter(u: &Ui, p: &Player, next: bool, margin: f64) -> Option<f64> {
    let pos = p.position().unwrap_or(u.details.position);
    let chapters = &u.details.chapters;
    if next {
        chapters.iter().find(|c| c.0 > pos + 0.2)
    } else {
        chapters.iter().rev().find(|c| c.0 < pos - margin)
    }
    .map(|c| c.0)
}
impl Frontend {
    fn set_speed(&mut self, speed: u16, p: &mut Player, t: &mut Transport) -> Result<()> {
        p.send(Command::Speed(speed))?;
        if t.speed != 100 {
            self.last_speed = t.speed
        }
        t.speed = speed;
        self.ui.speed = speed;
        Ok(())
    }
    fn operation(
        &mut self,
        op: Op,
        w: &Window,
        p: &mut Player,
        t: &mut Transport,
    ) -> Result<Request> {
        let u = &mut self.ui;
        let steps = u.bindings.profile().steps;
        let duration = u.details.duration;
        match op {
            Op::About => {
                // SAFETY: both strings and the owner HWND live through the modal call.
                unsafe {
                    MessageBoxW(
                        Some(w.hwnd),
                        &windows::core::HSTRING::from(concat!(
                            "MinFrame by DDRMin\n",
                            env!("CARGO_PKG_VERSION"),
                            " · Windows x64"
                        )),
                        windows::core::w!("About MinFrame"),
                        MB_OK | MB_ICONINFORMATION,
                    );
                }
            }
            Op::Reveal => {
                u.visible = true;
                u.focus = Some(Button::Play.into())
            }
            Op::Focus => {
                u.show();
                u.focus = Some(Button::Play.into())
            }
            Op::Volume(up) => {
                let v = if up {
                    t.volume.saturating_add(steps[4] as u8).min(100)
                } else {
                    t.volume.saturating_sub(steps[4] as u8)
                };
                p.send(Command::Volume(v))?;
                t.volume = v;
                u.volume = v;
            }
            Op::Seek(i, forward) => {
                p.seek_interactive(i32::from(steps[i]) * if forward { 1 } else { -1 })?
            }
            Op::Start => p.seek_to(0.)?,
            Op::Middle if duration > 0. => p.seek_to(duration / 2.)?,
            Op::NearEnd if duration > 0. => p.seek_to((duration - 30.).max(0.))?,
            Op::NearEnd | Op::Middle => (),
            Op::Speed(dir) => {
                let speed = if dir == 0 {
                    if t.speed == 100 { self.last_speed } else { 100 }
                } else {
                    t.speed
                        .saturating_add_signed(dir * steps[5] as i16)
                        .clamp(25, 400)
                };
                self.set_speed(speed, p, t)?
            }
            Op::Section(change) => {
                let next = u.section.changed(change, p.position(), duration)?;
                p.repeat_section(next.active())?;
                u.section = next;
                if self.diagnostics {
                    eprintln!("event=section active={:?}", next.active())
                }
            }
            Op::Keyframe(next) => p.keyframe(next)?,
            Op::Frame(forward) => {
                p.frame(forward)?;
                t.state.paused(true);
                u.stage = Stage::Paused;
            }
            Op::File(next) => {
                let len = u.files.len();
                if len > 0 {
                    return Ok(Request::Select(
                        (u.current + if next { 1 } else { len - 1 }) % len,
                    ));
                }
            }
            Op::Chapter(next) => {
                if let Some(target) = chapter(u, p, next, 0.2) {
                    p.seek_to(target)?
                }
            }
            Op::Cycle(sub) => {
                let list = p.tracks(sub);
                if !list.is_empty() {
                    let i = list
                        .iter()
                        .position(|v| v.2)
                        .map_or(0, |i| (i + 1) % list.len());
                    p.track(sub, Some(list[i].0))?
                }
            }
            Op::LoadSub => {
                if let Some(path) = shell::pick(w.hwnd, shell::Purpose::Subtitle, None)? {
                    p.add_subtitle(&Media::open(path)?)?
                }
            }
            Op::Visibility => p.toggle_subtitles()?,
            Op::Delay(sub, n) => p.delay(sub, n * i32::from(steps[if sub { 6 } else { 7 }]))?,
            Op::Position(n) => u.adjust_subtitle_position(n * i32::from(steps[8])),
            Op::Font(n) => p.subtitle_scale(n * i32::from(steps[9]))?,
            Op::Size(n) if !u.fullscreen => {
                let v = &u.details.video;
                if v.width > 0 && v.height > 0 {
                    // SAFETY: query the current non-client extents and resize only this window.
                    unsafe {
                        if IsZoomed(w.hwnd).as_bool() {
                            let _ = ShowWindow(w.hwnd, SW_RESTORE);
                        }
                        let mut r = RECT::default();
                        GetWindowRect(w.hwnd, &mut r)?;
                        let (cw, ch) = w.size()?;
                        let width =
                            (v.width.min(16384) as i32 * n / 2 + r.right - r.left - cw as i32)
                                .clamp(380, 16384);
                        let height =
                            (v.height.min(16384) as i32 * n / 2 + r.bottom - r.top - ch as i32)
                                .clamp(260, 16384);
                        SetWindowPos(
                            w.hwnd,
                            None,
                            0,
                            0,
                            width,
                            height,
                            SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
                        )?;
                    }
                }
            }
            Op::Size(_) => (),
        }
        Ok(Request::None)
    }
}
