//! Liquid layout. Positions, hit targets and accessibility all use the same nodes.
use super::layout::icon;
use super::*;

impl Ui {
    pub(super) fn liquid_bounds(&self, w: f32, h: f32) -> Option<(Rect, bool)> {
        let a = &self.a;
        let wide = a.wide();
        if (!wide && (!a.liquid() || a.get(Key::Layout) != 0 || !a.hidden.is_empty()))
            || a.buttons != Button::ALL
        {
            return None;
        }
        let width = if wide { w - 40. } else { (w - 32.).min(1070.) }.min(a.max_width());
        let button = a.number(Key::Size);
        let gap = a.number(Key::Gap);
        let step = button + gap + 3.;
        let minimum = if wide {
            (step * 7. + 84.).max(395.)
        } else {
            (step * 10. + 88.).max(510.)
        };
        if width < minimum || h < (if wide { 212. } else { 250. }) {
            return None;
        }
        let roomy = !wide && width >= step * 18. + 120.;

        let ph = button + if roomy { 98. } else { 82. };
        let bottom = a.number(Key::Bottom).min((h - ph - 38.).max(0.));
        let r = Rect::new((w - width) / 2., h - ph - bottom, width, ph);
        Some((r, roomy))
    }
    pub(super) fn liquid_bar(&self, r: Rect, roomy: bool) -> Panel {
        use Button::*;
        let a = &self.a;
        let wide = a.wide();
        let width = r.w;
        let button = a.number(Key::Size);
        let gap = a.number(Key::Gap);
        let step = button + gap + 3.;
        let mut p = Panel {
            bounds: r,
            kind: Kind::Transport,
            radius: a.number(Key::Radius),
            material: self.policy.material(a, false),
            nodes: vec![],
        };
        let pad = if wide {
            24.
        } else if roomy {
            34.
        } else {
            18.
        };
        let left = r.x + pad;
        let right = r.x + r.w - pad;
        let y = r.y
            + if wide {
                10.
            } else if roomy {
                9.
            } else {
                6.
            };
        let d = &self.details;
        let pos = self.preview.map_or(d.position, |f| f as f64 * d.duration);
        let mut header_end = right;
        if wide
            && width >= 560.
            && let Some((_, chapter)) = d.chapters.iter().rev().find(|c| c.0 <= pos)
            && !chapter.is_empty()
        {
            let span = (width * 0.21).min(280.);
            p.add(
                Rect::new(right - span, y, span, 25.),
                chapter,
                Face::Chapter,
                None,
            );
            header_end -= span + 12.;
        }
        let v = &self.details.video;
        let name = std::path::Path::new(&self.title)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or(&self.title);
        p.add(
            Rect::new(left, y, 23., 25.),
            "Video",
            Face::Icon('\u{e8b2}'),
            None,
        );
        let mut badges = vec![];
        if v.width > 0 && v.height > 0 {
            badges.push(match v.width {
                7680.. => "8K".to_owned(),
                3840.. => "4K".to_owned(),
                _ => format!("{}p", v.height),
            });
        }
        match v.transfer.as_str() {
            "pq" => badges.push("HDR".into()),
            "hlg" => badges.push("HLG".into()),
            _ => {}
        }
        let mut technical = vec![];
        if !v.codec.is_empty() {
            technical.push(v.codec.to_ascii_uppercase())
        }
        if let Some(depth) = v.depth {
            technical.push(format!("{depth}-bit"))
        }
        if let Some(fps) = v.fps {
            technical.push(format!("{fps:.3} FPS"))
        }
        let font = a.number(Key::Text) + if wide { 3. } else { 2. };
        let tech = technical.join("  ·  ");
        let reserve = badges
            .iter()
            .map(|s| s.len() as f32 * 6.2 + 19.)
            .sum::<f32>()
            + tech.chars().count() as f32 * 6.5
            + 58.;
        let limit = (header_end - left - reserve).clamp(92., width * 0.48);
        // Reserve the technical line before trimming long names. DirectWrite handles ellipsis.
        let units: f32 = name
            .chars()
            .map(|ch| match ch {
                'i' | 'l' | 'j' | '.' | ' ' | 'I' => 0.30,
                'W' | 'M' | 'w' | 'm' => 0.88,
                'A'..='Z' => 0.70,
                c if !c.is_ascii() => 1.,
                _ => 0.56,
            })
            .sum();
        let title_w = (units * font + 3.).clamp(24., limit);
        let mut x = left + 32.;
        p.text(Rect::new(x, y, title_w, 25.), name, font, false, true);
        x += title_w + 12.;
        for badge in badges {
            let len = badge.len() as f32 * 6.2 + 12.;
            if x + len > header_end {
                break;
            }
            p.add(Rect::new(x, y + 4., len, 17.), badge, Face::Badge, None);
            x += len + 7.;
        }
        if header_end - x > 54. {
            p.text(
                Rect::new(x + 6., y, header_end - x - 6., 25.),
                tech,
                if wide { 12.5 } else { 11.5 },
                false,
                false,
            )
        }
        let frac = self
            .preview
            .unwrap_or_else(|| (d.position / d.duration.max(0.001)).clamp(0., 1.) as f32);
        let stamp = |s: f64| {
            if a.get(Key::Clock) == 0 && roomy {
                let t = s.max(0.) as u64;
                format!("{:02}:{:02}:{:02}", t / 3600, t / 60 % 60, t % 60)
            } else {
                time(s, a.get(Key::Clock))
            }
        };
        let end = if a.on(Key::Remaining) {
            format!("−{}", stamp(d.duration - pos))
        } else {
            stamp(d.duration)
        };
        let edge = if roomy || d.duration >= 3600. || a.get(Key::Clock) == 1 {
            74.
        } else {
            53.
        };
        let rail_y = r.y
            + if roomy {
                39.
            } else if wide {
                37.
            } else {
                31.
            };
        p.text(
            Rect::new(left - 4., rail_y, edge - 8., 26.),
            stamp(pos),
            if wide { 13. } else { 12. },
            true,
            true,
        );
        p.text(
            Rect::new(right - edge + 10., rail_y, edge - 5., 26.),
            end,
            if wide { 13. } else { 12. },
            true,
            !wide,
        );
        p.add(
            Rect::new(left + edge, rail_y, right - left - 2. * edge, 26.),
            "Seek",
            Face::Slider(
                frac,
                d.chapters
                    .iter()
                    .filter(|_| d.duration > 0.)
                    .map(|c| (c.0 / d.duration) as f32)
                    .collect(),
                d.buffered.map(|f| (f / d.duration.max(0.001)) as f32),
            ),
            (d.duration > 0.).then_some(Action::Seek),
        );
        let row = r.y + r.h - button / 2. - if roomy { 20. } else { 17. };
        let center = r.x + width / 2.;
        let mid = button
            + if wide {
                2.
            } else if roomy {
                20.
            } else {
                10.
            };
        let stride = if roomy {
            (width * 0.084).min(step * 2.3)
        } else {
            step + 6.
        };
        let mut add = |b: Button, cx: f32, span: f32| {
            if a.hidden.contains(&b) {
                return;
            }
            let label = match b {
                Play if self.stage == Stage::Playing => "Pause",
                Mute if self.muted => "Unmute",
                _ => b.name(),
            };
            let height = if b == Play { mid } else { button };
            let face = match b {
                Volume => Face::Slider(
                    if self.muted {
                        0.
                    } else {
                        self.volume as f32 / 100.
                    },
                    vec![],
                    None,
                ),
                Speed => Face::Speed,
                Audio => Face::Icon('\u{e7f6}'),
                Subtitles => Face::Icon('\u{e8bd}'),
                Back => Face::Icon('\u{e7a7}'),
                Forward => Face::Icon('\u{e7a6}'),
                Fullscreen => Face::Icon(if self.fullscreen {
                    '\u{e73f}'
                } else {
                    '\u{e740}'
                }),
                _ => Face::Icon(icon(b, self)),
            };
            let label = if wide && matches!(b, Back | Forward) {
                format!("{label} {} seconds", self.bindings.profile().steps[0])
            } else if b == Speed {
                format!("{:.2} ×", self.speed as f32 / 100.)
            } else {
                label.to_owned()
            };
            p.add(
                Rect::new(cx - span / 2., row - height / 2., span, height),
                label,
                face,
                Some(b.into()),
            );
        };
        if wide {
            let stride = step + 11.;
            let volume = (center - stride - left - button * 1.5 - 12.).min(72.);
            add(Mute, left + 9., button);
            if volume >= 40. {
                add(Volume, left + button + volume / 2., volume);
            }
            add(Back, center - stride, button);
            add(Play, center, mid);
            add(Forward, center + stride, button);
            let mut x = right - 9.;
            let mut actions = vec![];
            for b in [Fullscreen, More, Audio, Subtitles, Playlist] {
                if !a.hidden.contains(&b) && x >= center + stride + step {
                    actions.push(b);
                    x -= step;
                }
            }
            for b in [Subtitles, Audio, Playlist, More, Fullscreen] {
                if actions.contains(&b) {
                    x += step;
                    add(b, x, button);
                }
            }
            return p;
        }
        let margin = if roomy { width * 0.212 } else { width * 0.24 };
        let split = center - margin;
        add(Mute, left + 10., button);
        let volume_width = (split - left - button - 51.).min(110.);
        if volume_width >= 46. {
            add(Volume, left + button + 6. + volume_width / 2., volume_width)
        }
        for (b, offset) in [
            (Back, -2.0_f32),
            (Previous, -1.),
            (Play, 0.),
            (Next, 1.),
            (Forward, 2.),
        ] {
            if b == Play || stride * offset.abs() + button / 2. <= margin - 3. {
                add(
                    b,
                    center + stride * offset,
                    if b == Play { mid } else { button },
                );
            }
        }
        let mut x = right + button / 2. - 10.;
        let space = x - center - margin - 3.;
        let speed = 62.;
        let mut keep = vec![Fullscreen, More];
        let mut used = 2. * button + gap;
        for b in [Audio, Subtitles, Speed] {
            let cost = if b == Speed { speed } else { button };
            if used + cost + gap <= space {
                keep.push(b);
                used += cost + gap;
            }
        }
        let spacing = gap + ((space - used) / (keep.len() - 1) as f32).clamp(0., 13.);
        for b in [Fullscreen, More, Speed, Subtitles, Audio]
            .into_iter()
            .filter(|b| keep.contains(b))
        {
            let span = if b == Speed { speed } else { button };
            add(b, x - span / 2., span);
            x -= span + spacing;
        }
        // Keep keyboard navigation in visual order.
        p.nodes.sort_by(|a, b| {
            (a.rect.y + a.rect.h / 2.)
                .total_cmp(&(b.rect.y + b.rect.h / 2.))
                .then_with(|| a.rect.x.total_cmp(&b.rect.x))
        });
        if roomy {
            for x in [split, center + margin] {
                p.add(Rect::new(x, row - 17., 1., 34.), "", Face::Divider, None)
            }
        }
        if volume_width >= 46. {
            p.text(
                Rect::new(left + button + volume_width + 14., row - 12., 33., 24.),
                format!("{}", if self.muted { 0 } else { self.volume }),
                13.,
                true,
                true,
            )
        }
        p
    }
    pub(super) fn media_picker(
        &mut self,
        w: f32,
        h: f32,
        measure: &mut dyn FnMut(&str, f32) -> Option<f32>,
    ) -> Option<Panel> {
        let pop = self.popup.as_ref()?;
        let (trigger, glyph) = match pop.menu {
            Menu::Audio => (Button::Audio, Face::Icon('\u{e7f6}')),
            Menu::Subtitles => (Button::Subtitles, Face::Icon('\u{e8bd}')),
            Menu::Playlist => (Button::Playlist, Face::PlaylistIcon),
            _ => return None,
        };
        let anchor = self
            .frame
            .node(trigger.into())
            .map_or(pop.anchor, |n| n.rect);
        let min_y = if self.a.on(Key::Chrome) && !self.fullscreen {
            CAPTION_HEIGHT + 12.
        } else {
            12.
        };
        let bottom = self
            .frame
            .panels
            .iter()
            .find(|p| p.kind == Kind::Transport)
            .map_or(h - 12., |p| p.bounds.y - 18.);
        // Even a compact viewport needs room for Off and the first subtitle.
        let minimum = if h - min_y >= 144. { 2 } else { 1 };
        let capacity = (((bottom - min_y - 68.) / 32.) as usize).clamp(minimum, 10);
        let (title, rows, total) = self.menu_page(pop.menu, pop.scroll, capacity);
        let count = rows.len();
        let pop = self.popup.as_mut()?;
        pop.anchor = anchor;
        pop.scroll = pop.scroll.min(total - count);
        let font = self.a.value(Key::Font);
        let size = self.a.number(Key::Text);
        let start = pop.scroll;
        let previous = pop
            .measured
            .as_ref()
            .filter(|p| p.font == font && p.size == size);
        let preferred = if let Some(p) = previous.filter(|p| p.start == start && p.count == count) {
            p.width
        } else {
            // Labels begin 58 units from the left. Keep 22 on the right for
            // breathing room and the scrollbar, plus rounding for fractional glyphs.
            let mut width_of = |text: &str, em: f32| {
                measure(text, em).unwrap_or_else(|| text.chars().count() as f32 * em * 0.6)
            };
            let longest = rows
                .iter()
                .map(|row| width_of(&row.0, size))
                .fold(0., f32::max);
            let width = (longest.max(width_of(title, 15.)).ceil() + 80.)
                .max(160.)
                // Don't shrink the click target under the pointer while scrolling.
                .max(previous.map_or(0., |p| p.width));
            pop.measured = Some(PickerSize {
                start,
                count,
                font,
                size,
                width,
            });
            width
        };
        let width = preferred.min(560.).min(w - 24.);
        let height = 68. + count as f32 * 32.;
        let r = Rect::new(
            (anchor.x + anchor.w / 2. - width / 2.).clamp(12., (w - width - 12.).max(12.)),
            (bottom - height).max(min_y),
            width,
            height,
        );
        let mut p = Panel {
            bounds: r,
            radius: self.a.number(Key::Radius).min(18.),
            material: self.policy.material(&self.a, true),
            kind: Kind::Popup,
            nodes: vec![],
        };
        p.add(Rect::new(r.x + 18., r.y + 10., 28., 30.), "", glyph, None);
        p.text(
            Rect::new(r.x + 58., r.y + 9., width - 78., 32.),
            title,
            15.,
            false,
            true,
        );
        p.add(
            Rect::new(r.x + 14., r.y + 47., width - 28., 1.),
            "",
            Face::Divider,
            None,
        );
        for (i, Row(label, _, act, selected)) in rows.into_iter().enumerate() {
            let footer = act == Some(Action::Menu(Menu::Output));
            let y = r.y + 53. + i as f32 * 32.;
            if footer {
                p.add(
                    Rect::new(r.x + 14., y, width - 28., 1.),
                    "",
                    Face::Divider,
                    None,
                )
            }
            p.nodes.push(Node {
                rect: Rect::new(
                    r.x + 10.,
                    y + if footer { 5. } else { 0. },
                    width - 20.,
                    32.,
                ),
                label,
                face: Face::Track,
                action: act,
                selected,
            })
        }
        if total > count {
            let unit = count as f32 * 32. / total as f32;
            p.add(
                Rect::new(
                    r.x + width - 6.,
                    r.y + 53. + unit * pop.scroll as f32,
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
