use super::*;

pub const ROW: f32 = 34.;
/// Shared by caption painting, hit testing and the Appearance workspace.
pub const CAPTION_HEIGHT: f32 = 30.;
pub const CAPTION_BUTTON: f32 = 42.;
pub fn viewport(size: (u32, u32), dpi: u32, a: &Appearance, full: bool) -> (f32, f32, f32) {
    let scale =
        dpi.max(1) as f32 / 96. * a.number(if full { Key::FullScale } else { Key::Scale }) / 100.;
    let scale = scale
        .min(size.0 as f32 / 264.)
        .min(size.1 as f32 / 190.)
        .max(0.1);
    (size.0 as f32 / scale, size.1 as f32 / scale, scale)
}
fn panel(kind: Kind, bounds: Rect, radius: f32, material: Material) -> Panel {
    Panel {
        bounds,
        kind,
        radius,
        material,
        nodes: vec![],
    }
}
pub(super) fn icon(b: Button, u: &Ui) -> char {
    use Button::*;
    match b {
        Play if u.stage == Stage::Playing => '\u{e769}',
        Play => '\u{e768}',
        Back => '\u{e72b}',
        Forward => '\u{e72a}',
        Previous => '\u{e892}',
        Next => '\u{e893}',
        Mute if u.muted || u.volume == 0 => '\u{e74f}',
        Mute | Volume => '\u{e767}',
        Audio => '\u{e8d6}',
        Subtitles => '\u{e7f0}',
        Settings => '\u{e713}',
        More => '\u{e712}',
        Fullscreen if u.fullscreen => '\u{e73f}',
        Fullscreen => '\u{e740}',
        Playlist => '\u{e90b}',
        Speed => '\u{ec4a}',
    }
}
impl Ui {
    pub fn layout(&mut self, w: f32, h: f32) {
        self.layout_with_text(w, h, &mut |_, _| None)
    }

    /// Measure single-line semibold labels in logical units using the active typeface.
    pub fn layout_with_text(
        &mut self,
        w: f32,
        h: f32,
        measure: &mut dyn FnMut(&str, f32) -> Option<f32>,
    ) {
        self.frame.panels.clear();
        self.wake_strip = Rect::default();
        if !w.is_finite() || !h.is_finite() || w < 200. || h < 145. {
            return;
        }
        let dashboard = self.appearance_open() && w >= 1060. && h >= 458.;
        if !dashboard {
            if self.playing() {
                let liquid = self.liquid_bounds(w, h);
                let bounds = liquid.map_or_else(|| self.transport_bounds(w, h), |v| v.0);
                self.wake_strip = Rect::new(0., bounds.y, w, h - bounds.y);
                if self.controls() {
                    let bar = match liquid {
                        Some((bounds, roomy)) => self.liquid_bar(bounds, roomy),
                        None => self.transport(bounds),
                    };
                    self.frame.panels.push(bar);
                    if self.fullscreen
                        && self.popup.is_none()
                        && self.wake_strip.contains(self.pointer)
                    {
                        self.hover = self.frame.hit(self.pointer);
                    }
                }
            } else {
                self.frame.panels.push(self.home(w, h))
            }
        }
        if !self.fullscreen
            && !(self.playing() && self.a.get(Key::Visibility) == 3 && self.popup.is_none())
            && (self.a.get(Key::Chrome) == 1
                || self.a.get(Key::Chrome) == 2 && (!self.playing() || self.controls()))
        {
            let h = CAPTION_HEIGHT;
            let mut bar = panel(Kind::Title, Rect::new(0., 0., w, h), 0., Material::Solid);
            let inset = 3. * CAPTION_BUTTON + 10.;
            bar.add(
                Rect::new(10., 0., 20., h),
                "MinFrame",
                Face::CaptionLogo,
                None,
            );
            if w >= 245. {
                bar.text(Rect::new(36., 0., 76., h), "MinFrame", 12., false, true);
            }
            if !dashboard && self.playing() && w >= 2. * inset + 96. {
                let title = std::path::Path::new(&self.title)
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or(&self.title);
                bar.text(
                    Rect::new(inset, 0., w - 2. * inset, h),
                    title,
                    12.,
                    true,
                    false,
                );
            } else if !self.playing() && w >= 380. {
                bar.text(Rect::new(105., 0., 90., h), "by DDRMin", 10.5, false, false);
            }
            let maximize = if self.maximized {
                ("Restore", '\u{e923}', Action::Maximize)
            } else {
                ("Maximize", '\u{e922}', Action::Maximize)
            };
            for (i, (label, glyph, action)) in [
                ("Close", '\u{e8bb}', Action::Close),
                maximize,
                ("Minimize", '\u{e921}', Action::Minimize),
            ]
            .into_iter()
            .enumerate()
            {
                bar.add(
                    Rect::new(w - CAPTION_BUTTON * (i + 1) as f32, 0., CAPTION_BUTTON, h),
                    label,
                    Face::Icon(glyph),
                    Some(action),
                );
            }
            self.frame.panels.push(bar)
        }
        if dashboard {
            self.frame.panels.push(self.appearance_page(w, h));
        } else if self.popup.is_some() {
            if let Some(p) = self.popup_panel(w, h, measure) {
                self.frame.panels.push(p)
            }
        } else if let Some(p) = self.tip(w, h) {
            self.frame.panels.push(p)
        }
        if self
            .focus
            .is_some_and(|a| !self.frame.focusables().any(|n| n.action == Some(a)))
        {
            self.focus = None
        }
        if self.popup.as_ref().is_some_and(|p| p.keyboard) && self.focus.is_none() {
            self.navigate(false)
        }
    }
    fn home(&self, w: f32, h: f32) -> Panel {
        let mut p = panel(Kind::Home, Rect::new(0., 0., w, h), 0., Material::Solid);
        let top = if self.a.on(Key::Chrome) && !self.fullscreen {
            CAPTION_HEIGHT
        } else {
            0.
        };
        if matches!(self.stage, Stage::Idle | Stage::Loading) {
            self.start_content(&mut p, Rect::new(0., top, w, h - top));
        } else {
            self.playback_result(&mut p, w, h);
        }
        p.add(
            Rect::new(w - 48., top + 8., 40., 36.),
            "Settings",
            Face::Icon(icon(Button::Settings, self)),
            Some(Button::Settings.into()),
        );
        p
    }
    fn start_content(&self, p: &mut Panel, area: Rect) {
        let loading = self.stage == Stage::Loading;
        if !loading {
            // First in tab order, behind Settings in reverse hit-test order.
            p.add(
                area,
                "Open file or folder",
                Face::OpenMedia,
                Some(Action::Open),
            );
        }
        let x = area.w * 0.5;
        let compact = area.h < 232.;
        let side = if compact { 36. } else { 58. };
        let gap = if compact { 2. } else { 8. };
        let title_h = if compact { 29. } else { 40. };
        let height = side + gap + title_h + 28.;
        let mut y = area.y + (area.h - height) * 0.5;
        if loading {
            y = y.min(area.y + area.h - height - 46.).max(area.y);
        }
        p.add(
            Rect::new(x - side * 0.5, y, side, side),
            "MinFrame",
            Face::Brand,
            None,
        );
        y += side + gap;
        p.text(
            Rect::new(12., y, area.w - 24., title_h),
            "MinFrame",
            if compact || area.w <= 360. { 21. } else { 29. },
            true,
            true,
        );
        y += title_h;
        p.text(
            Rect::new(12., y, area.w - 24., 28.),
            if loading {
                "Opening media…"
            } else {
                "Click or Drop to open media"
            },
            13.,
            true,
            false,
        );
        if loading {
            p.add(
                Rect::new(x - 56., y + 34., 112., 32.),
                "Cancel",
                Face::Pill(false),
                Some(Action::Stop),
            );
        }
    }
    fn playback_result(&self, p: &mut Panel, w: f32, h: f32) {
        let x = w / 2.;
        let y = h / 2. + 5.;
        let (title, sub, button) = if self.stage == Stage::Error {
            ("Couldn’t play this file", self.error.as_str(), "Retry")
        } else {
            ("Playback finished", self.title.as_str(), "Replay")
        };
        if h > 310. {
            p.add(
                Rect::new(x - 33., y - 120., 66., 58.),
                "MinFrame",
                Face::Brand,
                None,
            )
        }
        p.text(
            Rect::new(12., y - 54., w - 24., 40.),
            title,
            if w > 360. { 29. } else { 21. },
            true,
            true,
        );
        p.text(Rect::new(12., y - 12., w - 24., 28.), sub, 13., true, false);
        let width = (x - 16.).min(132.);
        p.add(
            Rect::new(x - width - 5., y + 35., width, 38.),
            button,
            Face::Pill(true),
            Some(Action::Replay),
        );
        p.add(
            Rect::new(x + 5., y + 35., width, 38.),
            "Open file",
            Face::Pill(false),
            Some(Action::Open),
        );
    }
    fn transport_bounds(&self, w: f32, h: f32) -> Rect {
        let a = &self.a;
        let mode = a.get(Key::Layout);
        let size = a.number(Key::Size);
        let width = if mode == 1 {
            w
        } else {
            (w - 20.).min(a.max_width()).min(match mode {
                2 => 420.,
                3 => 350.,
                _ => w,
            })
        };
        let ph = size + if mode == 3 { 48. } else { 76. };
        let bottom = if mode == 1 {
            0.
        } else {
            a.number(Key::Bottom).min((h - ph - 36.).max(0.))
        };
        Rect::new((w - width) / 2., h - bottom - ph, width, ph)
    }
    fn transport(&self, r: Rect) -> Panel {
        use Button::*;
        let a = &self.a;
        let mode = a.get(Key::Layout);
        let size = a.number(Key::Size);
        let gap = a.number(Key::Gap);
        let mut p = panel(
            Kind::Transport,
            r,
            if mode == 1 { 0. } else { a.number(Key::Radius) },
            self.policy.material(a, false),
        );
        let x = r.x + 17.;
        let inner = r.w - 34.;
        let d = &self.details;
        let (pos, frac) = self.timeline();
        let clock = |v| time(v, a.get(Key::Clock));
        let end = if a.on(Key::Remaining) {
            format!("−{}", clock(d.duration - pos))
        } else {
            clock(d.duration)
        };
        let stamp = format!("{}   /   {end}", clock(pos));
        let stamp_w = (stamp.len() as f32 * 7.5 + 10.).min(inner);
        if mode != 3 {
            p.text(
                Rect::new(x, r.y + 8., inner - stamp_w - 8., 24.),
                &self.title,
                a.number(Key::Text) + 1.,
                false,
                true,
            );
            p.text(
                Rect::new(x + inner - stamp_w, r.y + 8., stamp_w, 24.),
                &stamp,
                12.,
                true,
                false,
            );
        }
        let markers = d
            .chapters
            .iter()
            .filter(|_| d.duration > 0.)
            .map(|c| (c.0 / d.duration) as f32)
            .collect();
        p.add(
            Rect::new(x, r.y + if mode == 3 { 4. } else { 30. }, inner, 24.),
            "Seek",
            Face::Slider(
                frac,
                markers,
                d.buffered.map(|v| (v / d.duration.max(0.01)) as f32),
            ),
            (d.duration > 0.).then_some(Action::Seek),
        );
        let y = r.y + r.h - size - 12.;
        let bw = |b| {
            if b == Volume {
                72.
            } else if b == Play {
                size + 6.
            } else {
                size
            }
        };
        let available = inner
            - if mode == 3 {
                stamp_w.min(inner - 2. * size - gap - 10.)
            } else {
                0.
            };
        if mode == 3 {
            p.text(
                Rect::new(x, y, inner - available, size),
                stamp,
                12.,
                false,
                false,
            )
        }
        let mut keep = vec![];
        let mut occupied = 0.;
        for b in [
            Play, More, Fullscreen, Back, Forward, Mute, Volume, Previous, Next, Settings,
            Subtitles, Audio, Speed, Playlist,
        ] {
            if a.hidden.contains(&b)
                || mode == 3 && !matches!(b, Play | More | Fullscreen)
                || mode == 2
                    && matches!(
                        b,
                        Previous | Next | Audio | Subtitles | Speed | Playlist | Settings
                    )
            {
                continue;
            }
            let cost = bw(b) + if keep.is_empty() { 0. } else { gap };
            if occupied + cost <= available {
                keep.push(b);
                occupied += cost
            }
        }
        // Leave equal room on either side of Play in the stock layout.
        // Secondary commands stay reachable from More in smaller windows.
        let centered = mode < 2 && a.buttons == Button::ALL && keep.contains(&Play);
        let side = |list: &[Button], before: bool| -> f32 {
            let iter = Button::ALL.iter().filter(|b| list.contains(b));
            if before {
                iter.take_while(|b| **b != Play).map(|b| bw(*b) + gap).sum()
            } else {
                iter.rev()
                    .take_while(|b| **b != Play)
                    .map(|b| bw(*b) + gap)
                    .sum()
            }
        };
        let mut left = x + inner - available + (available - occupied) / 2.;
        if centered {
            let half = (available - bw(Play)) / 2.;
            for b in [
                Playlist, Speed, Audio, Subtitles, Settings, Next, Fullscreen, Forward,
            ] {
                if side(&keep, false) > half {
                    keep.retain(|v| *v != b)
                }
            }
            for b in [Volume, Mute, Previous, Back] {
                if side(&keep, true) > half {
                    keep.retain(|v| *v != b)
                }
            }
            left = x + half - side(&keep, true);
        }
        for &b in a.buttons.iter().filter(|b| keep.contains(b)) {
            if centered && b == Mute {
                left = x
            }
            if centered && matches!(b, Previous | Back | Play) {
                let offset = if b == Play {
                    0.
                } else if b == Back {
                    bw(Back) + gap
                } else {
                    bw(Previous)
                        + gap
                        + if keep.contains(&Back) {
                            bw(Back) + gap
                        } else {
                            0.
                        }
                };
                left = x + (inner - bw(Play)) / 2. - offset;
            }
            if centered
                && matches!(
                    b,
                    Audio | Subtitles | Speed | Playlist | Settings | Fullscreen | More
                )
            {
                left = x + inner
                    - Button::ALL
                        .iter()
                        .skip_while(|v| **v != b)
                        .filter(|v| keep.contains(v))
                        .map(|v| bw(*v) + gap)
                        .sum::<f32>()
                    + gap;
            }
            let rect = Rect::new(left, y, bw(b), size);
            let face = if b == Volume {
                Face::Slider(
                    if self.muted {
                        0.
                    } else {
                        self.volume as f32 / 100.
                    },
                    vec![],
                    None,
                )
            } else {
                Face::Icon(icon(b, self))
            };
            let label = match b {
                Play if self.stage == Stage::Playing => "Pause",
                Mute if self.muted => "Unmute",
                _ => b.name(),
            };
            let label = if matches!(b, Back | Forward) {
                format!("{label} {} seconds", self.bindings.profile().steps[0])
            } else {
                label.to_owned()
            };
            p.add(rect, label, face, Some(b.into()));
            left += bw(b) + gap;
        }
        p
    }
    fn tip(&self, w: f32, h: f32) -> Option<Panel> {
        let a = self.hover?;
        let n = self.frame.node(a)?;
        if matches!(n.face, Face::OpenMedia) || !self.a.on(Key::Tips) && !a.slider() {
            return None;
        }
        let s = match a {
            Action::Seek => time(
                self.details.duration * n.rect.fraction(self.pointer.0) as f64,
                self.a.get(Key::Clock),
            ),
            Action::Button(Button::Volume) => format!("{}%", self.volume),
            _ => {
                let keys = self.bindings.label(a);
                if keys.is_empty() {
                    n.label.clone()
                } else {
                    format!("{}  ·  {keys}", n.label)
                }
            }
        };
        let width = (s.len() as f32 * 7. + 24.).min(w - 8.);
        let x = if a == Action::Seek {
            self.pointer.0
        } else {
            n.rect.x + n.rect.w / 2.
        };
        let y = if n.rect.y > 40. {
            n.rect.y - 34.
        } else {
            n.rect.y + n.rect.h + 3.
        };
        let r = Rect::new(
            (x - width / 2.).clamp(4., w - width - 4.),
            y.min(h - 32.),
            width,
            28.,
        );
        let mut p = panel(Kind::Tip, r, 8., Material::Solid);
        p.text(r, s, 12., true, false);
        Some(p)
    }
    pub fn scroll(&mut self, delta: isize) {
        if let Some(p) = &mut self.popup {
            p.scroll = p.scroll.saturating_add_signed(delta);
            self.focus = None;
            self.hover = None
        }
    }
    fn popup_panel(
        &mut self,
        w: f32,
        h: f32,
        measure: &mut dyn FnMut(&str, f32) -> Option<f32>,
    ) -> Option<Panel> {
        let pop = self.popup.as_ref()?;
        let menu = pop.menu;
        if matches!(menu, Menu::Audio | Menu::Subtitles | Menu::Playlist) {
            return self.media_picker(w, h, measure);
        }
        let capacity = (((h - 74.) / ROW) as usize).clamp(1, 12);
        let (title, rows, len) = self.menu_page(menu, pop.scroll, capacity);
        let info = self.popup.as_mut()?;
        let width = (w - 16.).min(match menu {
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
            | Menu::Summary
            | Menu::System => 520.,
            Menu::More => 374.,
            Menu::Category(_) => 346.,
            _ => 276.,
        });
        let count = rows.len();
        info.scroll = info.scroll.min(len - count);
        let height = 54. + count as f32 * ROW;
        let centered =
            width > 374. || matches!(menu, INPUT | Menu::Record(..) | Menu::Conflict(..));
        let anchor = if centered {
            Rect::new(w / 2., 0., 0., 0.)
        } else {
            info.anchor
        };
        let y = if centered {
            (h - height) / 2.
        } else if anchor.y > height + 16. {
            anchor.y - height - 8.
        } else {
            anchor.y + anchor.h + 6.
        };
        let r = Rect::new(
            (anchor.x + anchor.w / 2. - width / 2.).clamp(8., w - width - 8.),
            y.clamp(8., h - height - 8.),
            width,
            height,
        );
        let mut p = panel(
            Kind::Popup,
            r,
            self.a.number(Key::Radius).min(18.),
            if matches!(self.stage, Stage::Playing | Stage::Paused) {
                self.policy.material(&self.a, true)
            } else {
                Material::Solid
            },
        );
        p.text(
            Rect::new(r.x + 16., r.y + 6., width - 62., 34.),
            title,
            15.,
            false,
            true,
        );
        let back = menu.parent();
        p.add(
            Rect::new(r.x + width - 40., r.y + 5., 32., 32.),
            if back.is_some() { "Back" } else { "Close" },
            Face::Icon(if back.is_some() {
                '\u{e72b}'
            } else {
                '\u{e8bb}'
            }),
            Some(if back.is_some() {
                Action::Parent
            } else {
                Action::CloseMenu
            }),
        );
        for (i, Row(label, value, act, selected)) in rows.into_iter().enumerate() {
            let rect = Rect::new(r.x + 7., r.y + 44. + i as f32 * ROW, width - 14., ROW);
            p.nodes.push(Node {
                rect,
                action: act,
                label,
                face: Face::Row(value),
                selected,
            });
        }
        if len > count {
            let unit = count as f32 * ROW / len as f32;
            p.add(
                Rect::new(
                    r.x + width - 5.,
                    r.y + 44. + unit * info.scroll as f32,
                    2.,
                    unit * count as f32,
                ),
                "",
                Face::Swatch(Palette::new(&self.a, self.policy).muted),
                None,
            )
        }
        Some(p)
    }
}
