//! Responsive Appearance workspace. All choices also remain available in the compact menus.
use super::*;

#[derive(Debug, Clone, PartialEq)]
pub enum Widget {
    Card,
    Sidebar,
    Link(char),
    Option(Key, usize, &'static str),
    Dot(u32),
    Radio,
    Switch(Key, &'static str),
    Level(Key),
    Segment,
    Preview,
    Customize,
}

/// Compact visualization of the selected layout on the settings page.
pub fn preview_bar(r: Rect, a: &Appearance) -> (Rect, f32) {
    let layout = a.get(Key::Layout);
    let width = r.w * [0.79, 1., 0.65, 0.48, 0.94][layout];
    let size = (width / 6.6).clamp(25., 40.);
    let bar = Rect::new(
        r.x + (r.w - width) / 2.,
        r.y + r.h - size - if layout == 1 { 10. } else { 24. },
        width,
        size + 10.,
    );
    let radius = if layout == 1 {
        0.
    } else {
        a.number(Key::Radius) * 0.77
    };
    (bar, radius)
}

impl Appearance {
    pub fn switch(&mut self, k: Key) {
        match k {
            Key::Visibility => self.set(k, usize::from(self.get(k) == 0)),
            Key::Lens => self.set(k, if self.on(k) { 0 } else { 2 }),
            _ => self.step(k, 1),
        }
    }
    /// Numeric choices retain their original serialized indices.
    pub(super) fn stops(k: Key) -> Vec<usize> {
        let mut indices = (0..k.items().len()).collect::<Vec<_>>();
        indices.sort_by_key(|i| k.items()[*i].parse::<u32>().unwrap_or_default());
        indices
    }
    pub fn level(&self, k: Key) -> f32 {
        let list = Self::stops(k);
        list.iter()
            .position(|&i| i == self.get(k))
            .unwrap_or_default() as f32
            / (list.len() - 1) as f32
    }
    pub fn adjust(&mut self, k: Key, f: f32) {
        let list = Self::stops(k);
        self.set(
            k,
            list[(f.clamp(0., 1.) * (list.len() - 1) as f32).round() as usize],
        )
    }
    pub fn step_slider(&mut self, k: Key, step: isize) {
        self.adjust(
            k,
            self.level(k) + step as f32 / (k.items().len() - 1) as f32,
        );
    }
}

impl Panel {
    fn widget(
        &mut self,
        r: Rect,
        label: &str,
        widget: Widget,
        action: Option<Action>,
        selected: bool,
    ) {
        self.nodes.push(Node {
            rect: r,
            label: label.into(),
            face: Face::Settings(widget),
            action,
            selected,
        });
    }
    fn card(&mut self, r: Rect, title: &str) {
        self.widget(r, "", Widget::Card, None, false);
        self.text(
            Rect::new(r.x + 13., r.y + 6., r.w - 26., 20.),
            title,
            12.,
            false,
            true,
        )
    }
    fn tiles<const N: usize>(
        &mut self,
        r: Rect,
        k: Key,
        choices: [(usize, &'static str, &'static str); N],
        a: &Appearance,
    ) {
        let gap = if N > 4 { 4. } else { 8. };
        let width = (r.w - (N - 1) as f32 * gap) / N as f32;
        for (i, (value, name, detail)) in choices.into_iter().enumerate() {
            self.widget(
                Rect::new(r.x + i as f32 * (width + gap), r.y, width, r.h),
                name,
                Widget::Option(k, value, detail),
                Some(Action::Choose(k, value)),
                a.get(k) == value,
            )
        }
    }
}

impl Ui {
    pub fn appearance_open(&self) -> bool {
        self.popup
            .as_ref()
            .is_some_and(|p| p.menu == Menu::Category(Page::Appearance))
    }
    pub fn dashboard(&self) -> bool {
        self.frame.panels.iter().any(|p| {
            p.kind == Kind::Popup
                && p.nodes
                    .iter()
                    .any(|n| matches!(n.face, Face::Settings(Widget::Preview)))
        })
    }
    pub(super) fn appearance_page(&self, w: f32, h: f32) -> Panel {
        use super::Menu;
        use Key::*;
        let a = &self.a;
        let top = if a.on(Chrome) && !self.fullscreen {
            CAPTION_HEIGHT
        } else {
            0.
        };
        let avail = h - top;
        let mut p = Panel {
            kind: Kind::Popup,
            bounds: Rect::new(0., top, w, avail),
            radius: 0.,
            material: super::Material::Solid,
            nodes: vec![],
        };
        let nav = (w * 0.128).clamp(154., 218.);
        let gap = (w * 0.011).clamp(10., 20.);
        let content = w - nav - 4. * gap;
        let left = Rect::new(
            nav + gap,
            top + 12.,
            content * 0.411,
            (avail - 24.).min(620.),
        );
        let mid = Rect::new(left.x + left.w + gap, left.y, content * 0.285, left.h);
        let right = Rect::new(mid.x + mid.w + gap, left.y, content * 0.304, left.h);
        let bottom = left.y + left.h;
        p.widget(
            Rect::new(0., top, nav, avail),
            "",
            Widget::Sidebar,
            None,
            false,
        );
        p.add(
            Rect::new(17., top + 8., 24., 30.),
            "",
            Face::Icon('\u{e713}'),
            None,
        );
        p.text(
            Rect::new(48., top + 8., nav - 90., 30.),
            "Settings",
            14.,
            false,
            true,
        );
        p.add(
            Rect::new(nav - 38., top + 7., 32., 32.),
            "Close settings",
            Face::Icon('\u{e8bb}'),
            Some(Action::CloseMenu),
        );
        p.text(
            Rect::new(left.x, top + 7., left.w, 30.),
            "Appearance",
            21.,
            false,
            true,
        );
        p.text(
            Rect::new(left.x, top + 35., left.w, 19.),
            "Customize the look and feel of MinFrame.",
            12.,
            false,
            false,
        );
        let cards = left.h - 70.;
        let theme = Rect::new(left.x, top + 62., left.w, cards * 0.426);
        let accent = Rect::new(left.x, theme.y + theme.h + 10., left.w, cards * 0.254);
        let materials = Rect::new(left.x, accent.y + accent.h + 10., left.w, cards * 0.32);
        let inside = |r: Rect| Rect::new(r.x + 12., r.y + 29., r.w - 24., r.h - 39.);
        p.card(theme, "Theme");
        p.tiles(
            inside(theme),
            Theme,
            [
                (3, "System", "Follow Windows"),
                (1, "Light", "Clean and bright"),
                (0, "Dark", "Comfortable"),
                (2, "OLED", "True black"),
            ],
            a,
        );
        p.card(accent, "Accent Colour");
        let x = accent.x + 13.;
        let sw = (accent.w * 0.51 / 7.).min(36.);
        let sx = accent.x + accent.w - sw * 7. - 11.;
        for (i, (name, v)) in [("Windows accent", 1), ("Custom colour", 2)]
            .into_iter()
            .enumerate()
        {
            p.widget(
                Rect::new(x, accent.y + 27. + i as f32 * 21., sx - x - 3., 21.),
                name,
                Widget::Radio,
                Some(Action::Choose(Accent, v)),
                a.get(Accent) == v || v == 2 && a.get(Accent) != 1,
            )
        }
        for (i, rgb) in [
            0x6bc6ff, 0x7186ff, 0xb984ed, 0x46c49a, 0xf7b348, 0xff7474, 0,
        ]
        .into_iter()
        .enumerate()
        {
            let act = if rgb == 0 {
                Action::Color
            } else {
                Action::Accent(rgb)
            };
            p.widget(
                Rect::new(
                    sx + i as f32 * sw,
                    accent.y + accent.h / 2. + 4. - sw / 2.,
                    sw,
                    sw,
                ),
                [
                    "Sky",
                    "Indigo",
                    "Violet",
                    "Jade",
                    "Amber",
                    "Coral",
                    "Pick custom colour",
                ][i],
                Widget::Dot(rgb),
                Some(act),
                rgb != 0
                    && ((a.get(Accent) == 2 && a.custom == rgb) || (a.get(Accent) == 3 && i == 0)),
            )
        }
        p.card(materials, "Material");
        p.tiles(
            inside(materials),
            Material,
            [
                (0, "Frosted Glass", "Soft blur"),
                (1, "Liquid Glass", "Blur + lens"),
                (2, "Translucent", "Clear and light"),
                (3, "Solid", "Opaque"),
            ],
            a,
        );
        p.card(mid, "");
        let unit = mid.h / 400.;
        let line = |pos: f32, height: f32| {
            Rect::new(mid.x + 15., mid.y + unit * pos, mid.w - 30., height * unit)
        };
        for (pos, k, name, hint) in [
            (
                5.,
                Transparency,
                "Transparency",
                "Enable translucent and glass materials",
            ),
            (79., Blur, "Blur (Live)", "Blur the video behind controls"),
            (154., Lens, "Refraction", "Liquid edge magnification"),
            (
                319.,
                Visibility,
                "Auto-hide Controls",
                "Hide automatically during playback",
            ),
        ] {
            let on = if k == Visibility {
                a.get(k) == 0
            } else {
                a.on(k)
            };
            p.widget(
                line(pos, 38.),
                name,
                Widget::Switch(k, hint),
                Some(Action::Switch(k)),
                on,
            )
        }
        for (pos, k, name) in [
            (43., Opacity, "Panel Opacity"),
            (117., Sigma, "Blur Intensity"),
            (250., Pace, "Animation Speed"),
            (279., Radius, "Corner Radius"),
            (357., Timeout, "Auto-hide Delay"),
        ] {
            let r = line(pos, 30.);
            let span = (r.w * 0.36).clamp(92., 130.);
            p.text(Rect::new(r.x, r.y, span, r.h), name, 11.5, false, true);
            let rect = Rect::new(r.x + span, r.y, r.w - span - 48., r.h);
            let value = match k {
                Pace => format!("{:.2} ×", a.number(k) / 100.),
                Radius => format!("{} dp", a.value(k)),
                Timeout => format!("{}.0 s", a.value(k)),
                Sigma => format!("{} %", a.number(k) * 5.),
                _ => format!("{} %", a.value(k)),
            };
            p.widget(rect, name, Widget::Level(k), Some(Action::Adjust(k)), false);
            p.text(
                Rect::new(r.x + r.w - 46., r.y, 48., r.h),
                value,
                11.5,
                true,
                true,
            )
        }
        for pos in [75., 149., 197., 314.] {
            p.add(line(pos, 0.8), "", Face::Divider, None)
        }
        p.text(line(202., 20.), "Animations", 12., false, true);
        let r = line(224., 23.);
        let mut x = r.x;
        for (i, label) in [
            (1, "Full"),
            (2, "Reduced"),
            (3, "Off"),
            (0, "Follow System"),
        ] {
            let span = r.w
                * match i {
                    0 => 0.36,
                    2 => 0.26,
                    _ => 0.19,
                };
            p.widget(
                Rect::new(x, r.y, span, r.h),
                label,
                Widget::Segment,
                Some(Action::Choose(Motion, i)),
                a.get(Motion) == i,
            );
            x += span
        }
        p.card(right, "");
        p.add(
            Rect::new(right.x + 13., right.y + 8., 22., 24.),
            "",
            Face::Icon('\u{e7b3}'),
            None,
        );
        p.text(
            Rect::new(right.x + 43., right.y + 8., right.w - 52., 24.),
            "Live Preview",
            13.,
            false,
            true,
        );
        let preview = Rect::new(right.x + 13., right.y + 41., right.w - 26., right.h - 197.);
        p.widget(preview, "", Widget::Preview, None, false);
        let y = preview.y + preview.h + 8.;
        p.text(
            Rect::new(preview.x, y, preview.w, 22.),
            "Control Layout",
            12.,
            false,
            true,
        );
        p.tiles(
            Rect::new(preview.x, y + 27., preview.w, 64.),
            Layout,
            [
                (0, "Floating", ""),
                (2, "Compact", ""),
                (1, "Classic", ""),
                (3, "Minimal", ""),
                (4, "Wide", ""),
            ],
            a,
        );
        let action = Action::Menu(Menu::Category(Page::Buttons));
        p.widget(
            Rect::new(
                right.x + right.w / 2. - 95.,
                (y + 103.).min(bottom - 42.),
                190.,
                31.,
            ),
            "Customize Buttons…",
            Widget::Customize,
            Some(action),
            false,
        );
        let links = [
            ('\u{e713}', "All settings", Menu::Settings),
            ('\u{e790}', "Appearance", Menu::Category(Page::Appearance)),
            ('\u{e7f4}', "Controls", Menu::Category(Page::Layout)),
            ('\u{e7f8}', "Glass & shadow", Menu::Category(Page::Glass)),
            ('\u{e768}', "Timeline", Menu::Category(Page::Timeline)),
            ('\u{e7f4}', "Window", Menu::Category(Page::Behavior)),
            ('\u{e765}', "Input", Menu::Category(Page::Input)),
            ('\u{e776}', "Accessibility", Menu::Category(Page::Access)),
            ('\u{e8d2}', "More styles", Menu::Style),
            ('\u{e74e}', "Presets", Menu::Category(Page::Presets)),
        ];
        for (i, (icon, label, menu)) in links.into_iter().enumerate() {
            p.widget(
                Rect::new(9., top + 51. + i as f32 * 35., nav - 18., 32.),
                label,
                Widget::Link(icon),
                Some(Action::Menu(menu)),
                i == 1,
            )
        }
        p
    }
}
