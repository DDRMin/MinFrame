//! UI-thread DirectWrite cache and Direct2D drawing. Context belongs to BeginDraw.
use super::overlay::Feedback;
mod highlights;
mod widgets;
use highlights::Highlights;
use player_core::ui::*;
use std::collections::HashMap;
use windows::{
    Win32::{
        Graphics::{
            Direct2D::{Common::*, *},
            DirectWrite::*,
            Imaging::{
                CLSID_WICImagingFactory, GUID_WICPixelFormat32bppPBGRA, IWICImagingFactory,
                WICConvertBitmapSource,
            },
        },
        System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance},
    },
    core::{HSTRING, Result, w},
};
use windows_numerics::Vector2;

#[derive(Hash, PartialEq, Eq)]
struct TextKey(String, String, u32, u32, u32, i32, bool);
pub struct Painter {
    factory: IDWriteFactory,
    cache: HashMap<TextKey, IDWriteTextLayout>,
    brush: ID2D1SolidColorBrush,
    highlights: std::cell::OnceCell<Option<Highlights>>,
    logo: Option<ID2D1Bitmap1>,
}

fn text_format(
    factory: &IDWriteFactory,
    font: &str,
    size: f32,
    bold: bool,
) -> Result<IDWriteTextFormat> {
    // SAFETY: DirectWrite copies the font and locale during creation.
    unsafe {
        let format = factory.CreateTextFormat(
            &HSTRING::from(font),
            None,
            if bold {
                DWRITE_FONT_WEIGHT_SEMI_BOLD
            } else {
                DWRITE_FONT_WEIGHT_NORMAL
            },
            DWRITE_FONT_STYLE_NORMAL,
            DWRITE_FONT_STRETCH_NORMAL,
            size,
            w!("en-us"),
        )?;
        format.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
        Ok(format)
    }
}

/// Use the same typeface and weight as drawing, without ellipsis or a GPU surface.
pub(super) fn layout(ui: &mut Ui, width: f32, height: f32) {
    let font = ui.a.value(Key::Font);
    let factory = std::cell::OnceCell::new();
    let mut format = None;
    ui.layout_with_text(width, height, &mut |text, size| {
        // SAFETY: the shared factory is acquired lazily on the UI thread.
        // The layout copies the UTF-16 input and writes into a local metrics record.
        unsafe {
            let factory: &IDWriteFactory = factory
                .get_or_init(|| DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED).ok())
                .as_ref()?;
            if !matches!(format, Some((em, _)) if em == size) {
                format = Some((size, text_format(factory, font, size, true).ok()?));
            }
            let wide: Vec<_> = text.encode_utf16().collect();
            let line = factory
                .CreateTextLayout(&wide, &format.as_ref()?.1, 4096., 32.)
                .ok()?;
            let mut metrics = DWRITE_TEXT_METRICS::default();
            line.GetMetrics(&mut metrics).ok()?;
            Some(metrics.width)
        }
    });
}

#[test]
fn picker_uses_shaped_glyph_widths() {
    let mut ui = Ui::new(Appearance::fresh(), Policy::default());
    ui.stage = Stage::Playing;
    let mut width = |label: &str| {
        ui.files = vec![label.to_owned()];
        ui.open(Menu::Playlist, Rect::default(), false);
        layout(&mut ui, 900., 480.);
        let width = ui.frame.panels.last().unwrap().bounds.w;
        ui.dismiss();
        width
    };
    assert!(width("WWWWWWWWWWWW.mkv") > width("iiiiiiiiiiii.mkv") + 40.);
}

fn load_logo(dc: &ID2D1DeviceContext) -> Result<ID2D1Bitmap1> {
    // SAFETY: the STA is live. LoadImage returns a private icon from our own
    // executable. WIC copies its pixels before we release it, even on error.
    unsafe {
        let factory: IWICImagingFactory =
            CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let icon = super::window::Icon::load(super::window::APP_ICON, 256)?;
        let bitmap = factory.CreateBitmapFromHICON(icon.0)?;
        let source = WICConvertBitmapSource(&GUID_WICPixelFormat32bppPBGRA, &bitmap)?;
        dc.CreateBitmapFromWicBitmap(&source, None)
    }
}
pub(super) fn color(rgb: u32, alpha: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: (rgb >> 16) as f32 / 255.,
        g: ((rgb >> 8) & 255) as f32 / 255.,
        b: (rgb & 255) as f32 / 255.,
        a: alpha,
    }
}
pub fn rect(r: Rect) -> D2D_RECT_F {
    D2D_RECT_F {
        left: r.x,
        top: r.y,
        right: r.x + r.w,
        bottom: r.y + r.h,
    }
}
impl Painter {
    pub fn new(dc: &ID2D1DeviceContext) -> Result<Self> {
        // SAFETY: UI device resources never leave this thread or device domain.
        unsafe {
            Ok(Self {
                factory: DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?,
                cache: HashMap::new(),
                brush: dc.CreateSolidColorBrush(&color(0, 1.), None)?,
                highlights: Default::default(),
                logo: load_logo(dc)
                    .inspect_err(|error| eprintln!("event=logo_unavailable error={error:?}"))
                    .ok(),
            })
        }
    }
    pub fn paint(
        &mut self,
        dc: &ID2D1DeviceContext,
        p: &Panel,
        u: &Ui,
        feedback: &Feedback,
    ) -> Result<()> {
        // SAFETY: within the matched surface draw. Grayscale avoids ClearType colour fringes on alpha.
        unsafe {
            dc.Clear(None);
            dc.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE)
        }
        let mut canvas = Canvas {
            dc,
            painter: self,
            feedback,
            a: &u.a,
            seconds: u.bindings.profile().steps[0],
            c: Palette::new(&u.a, u.policy),
            glass_feedback: !u.policy.battery
                && u.policy.material(&u.a, p.kind == Kind::Popup) != Material::Solid,
        };
        canvas.background(p);
        for n in &p.nodes {
            canvas.node(n, u, p.kind)?
        }
        Ok(())
    }
}
struct Canvas<'a> {
    dc: &'a ID2D1DeviceContext,
    painter: &'a mut Painter,
    feedback: &'a Feedback,
    a: &'a Appearance,
    seconds: u16,
    c: Palette,
    glass_feedback: bool,
}
impl Canvas<'_> {
    fn shape(&self, r: Rect, rad: f32, rgb: u32, alpha: f32, line: f32) {
        if r.w <= 0. || r.h <= 0. || alpha <= 0. {
            return;
        }
        let rr = D2D1_ROUNDED_RECT {
            rect: rect(r),
            radiusX: rad,
            radiusY: rad,
        };
        // SAFETY: brush is from this device. Parameters are copied synchronously.
        unsafe {
            let b = &self.painter.brush;
            b.SetColor(&color(rgb, alpha));
            if line > 0. {
                self.dc.DrawRoundedRectangle(&rr, b, line, None)
            } else {
                self.dc.FillRoundedRectangle(&rr, b)
            }
        }
    }
    fn text(
        &mut self,
        r: Rect,
        s: &str,
        size: f32,
        rgb: u32,
        center: bool,
        bold: bool,
    ) -> Result<()> {
        let align = if center {
            DWRITE_TEXT_ALIGNMENT_CENTER
        } else {
            DWRITE_TEXT_ALIGNMENT_LEADING
        };
        self.aligned_text(r, s, size, rgb, align, bold)
    }
    fn aligned_text(
        &mut self,
        r: Rect,
        s: &str,
        size: f32,
        rgb: u32,
        align: DWRITE_TEXT_ALIGNMENT,
        bold: bool,
    ) -> Result<()> {
        if s.is_empty() || r.w < 4. || r.h < 4. {
            return Ok(());
        }
        let icon = s.starts_with(|ch: char| ('\u{e000}'..='\u{f8ff}').contains(&ch))
            && s.chars().count() == 1;
        let font = if icon {
            "Segoe Fluent Icons"
        } else {
            self.a.value(Key::Font)
        };
        let key = TextKey(
            s.into(),
            font.into(),
            size.to_bits(),
            r.w.to_bits(),
            r.h.to_bits(),
            align.0,
            bold,
        );
        let painter = &mut self.painter;
        // SAFETY: DirectWrite copies UTF-16 input. Cache owns layouts, not draw contexts.
        unsafe {
            let layout = if let Some(layout) = painter.cache.get(&key) {
                layout
            } else {
                let f = text_format(&painter.factory, font, size, bold)?;
                f.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
                f.SetTextAlignment(align)?;
                if !icon {
                    f.SetTrimming(
                        &DWRITE_TRIMMING {
                            granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                            ..Default::default()
                        },
                        &painter.factory.CreateEllipsisTrimmingSign(&f)?,
                    )?
                }
                let wide: Vec<_> = s.encode_utf16().collect();
                let layout = painter.factory.CreateTextLayout(&wide, &f, r.w, r.h)?;
                if painter.cache.len() >= 256 {
                    painter.cache.clear()
                }
                painter.cache.entry(key).or_insert(layout)
            };
            painter.brush.SetColor(&color(rgb, 1.));
            self.dc.DrawTextLayout(
                Vector2 { X: r.x, Y: r.y },
                layout,
                &painter.brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
            );
        }
        Ok(())
    }
    fn background(&self, p: &Panel) {
        let c = self.c;
        let a = self.a;
        let r = p.bounds;
        let rad = p.radius;
        if p.kind == Kind::Title {
            self.shape(
                r,
                0.,
                if c.bg == 0 || c.text != 0xffffff {
                    c.bg
                } else {
                    0x090c10
                },
                1.,
                0.,
            );
            self.shape(
                Rect::new(r.x, r.y + r.h - 0.6, r.w, 0.6),
                0.,
                c.text,
                0.10,
                0.,
            );
            return;
        }
        if p.kind == Kind::Home || p.nodes.iter().any(|n| matches!(n.face, Face::Settings(_))) {
            self.shape(r, 0., c.bg, 1., 0.);
            return;
        }
        let opacity = a.number(Key::Opacity) / 100.;
        let alpha = match p.material {
            Material::Solid => 1.,
            Material::Liquid => opacity.max(if c.text == 0xffffff { 0.24 } else { 0.52 }),
            Material::Frosted => opacity,
            Material::Translucent => opacity.max(0.72),
        };
        let menu = p.kind == Kind::Popup;
        if rad > 0. && a.on(Key::Shadow) {
            let strength = a.number(Key::Shadow)
                / if p.material == Material::Liquid {
                    180.
                } else {
                    100.
                };
            for step in 1..=10 {
                let d = step as f32;
                let mut area = r.inset(-d);
                area.y += 2.;
                self.shape(area, rad + d, c.shadow, strength * (11. - d) / 63., 0.);
            }
        }
        self.shape(
            r,
            rad,
            if p.material == Material::Liquid {
                c.glass
            } else if menu {
                c.raised
            } else if p.material == Material::Solid {
                c.surface
            } else {
                c.glass
            },
            if menu && p.material == Material::Liquid {
                alpha.max(0.48)
            } else if menu {
                alpha.max(0.86)
            } else {
                alpha
            },
            0.,
        );
        let rim = if a.on(Key::Rim) && p.material == Material::Liquid {
            if a.wide() && p.kind == Kind::Transport {
                0.18
            } else {
                0.32
            }
        } else {
            0.
        };
        if rim > 0. {
            // Soft edge highlights use concentric strokes entirely inside the mask.
            for i in 1..=5 {
                let d = i as f32;
                self.shape(
                    r.inset(d),
                    (rad - d).max(0.),
                    c.border,
                    0.009 * (6. - d),
                    1.2,
                )
            }
        }
        self.shape(
            r.inset(0.5),
            rad,
            c.border,
            a.number(Key::Border) / 100. + rim,
            0.85,
        );
    }
    fn node(&mut self, n: &Node, u: &Ui, kind: Kind) -> Result<()> {
        let a = self.a;
        let c = self.c;
        let r = n.rect;
        let hot = if a.on(Key::Hover) {
            self.feedback.weight(n.action, 0)
        } else {
            0.
        };
        let down = self.feedback.weight(n.action, 2);
        let focus = n.action.is_some() && u.focus == n.action;
        let sz = a.number(Key::Text);
        if let Face::Settings(widget) = &n.face {
            self.widget(n, widget, u, hot, down)?;
            if focus {
                self.shape(r.inset(-1.), 7., c.focus, 0.95, 1.6)
            }
            return Ok(());
        }
        if kind == Kind::Title
            && let Face::Icon(g) = n.face
        {
            let close = n.action == Some(Action::Close);
            let emphasis = hot.max(down);
            let tile = Rect::new(r.x + 2., r.y + 2., r.w - 4., r.h - 4.);
            if close && emphasis > 0. {
                self.shape(tile, 5., 0xc42b1c, emphasis * 0.96 + down * 0.04, 0.);
            } else {
                self.highlight(tile, 5., hot, down, 0.);
            }
            if focus {
                self.shape(tile, 5., c.focus, 1., 1.4);
            }
            return self.text(
                r,
                &g.to_string(),
                10.,
                if close && emphasis > 0.5 {
                    0xffffff
                } else {
                    c.text
                },
                true,
                false,
            );
        }
        let wide = a.wide() && kind == Kind::Transport;
        let liquid = wide || a.liquid() && kind == Kind::Transport;
        let open = self.feedback.weight(n.action, 3);
        let primary = (kind == Kind::Transport && n.action == Some(Button::Play.into()))
            || matches!(n.face, Face::Pill(true));
        // Wide's square Play target uses the entire circle for feedback.
        // Narrow fallback layouts have a pill-shaped target instead.
        let wide_play = wide && primary && r.w == r.h;
        let feedback = if wide_play { r } else { r.inset(1.) };
        let filled = a.get(Key::Icons) == 2;
        let radius = if matches!(n.face, Face::Row(_) | Face::Track) || liquid && !primary {
            8.
        } else {
            r.h / 2.
        };
        if primary && liquid {
            if !wide {
                self.ring(r);
            }
        } else if primary {
            if a.get(Key::Icons) == 1 {
                self.shape(r.inset(1.), radius, c.accent, 1., 1.6)
            } else {
                self.shape(r, radius, c.accent, 1., 0.)
            }
        } else if matches!(n.face, Face::Pill(false)) || filled && matches!(n.face, Face::Icon(_)) {
            self.shape(r.inset(1.), radius, c.text, 0.11, 0.)
        }
        if !matches!(n.face, Face::Slider(..) | Face::OpenMedia) {
            let focused = if kind == Kind::Popup {
                self.feedback.weight(n.action, 1)
            } else {
                0.
            };
            let selected = open.max(if n.selected { 0.55 } else { 0. });
            self.highlight(
                feedback.inset(-open),
                radius,
                hot.max(focused * 0.7),
                down,
                selected,
            );
        }
        if focus {
            if matches!(n.face, Face::OpenMedia) {
                self.shape(r.inset(4.), 8., c.focus, 1., 1.8);
            } else {
                self.shape(feedback, radius, c.focus, 1., 1.8)
            }
        }
        let fg = if primary && !liquid && a.get(Key::Icons) != 1 {
            c.ink
        } else {
            c.text
        };
        match &n.face {
            Face::Settings(_) | Face::OpenMedia => {}
            Face::CaptionLogo | Face::Brand => {
                let side = r.w.min(r.h);
                let Some(logo) = &self.painter.logo else {
                    return self.text(r, "\u{e768}", side * 0.6, c.accent, true, true);
                };
                let target = Rect::new(
                    r.x + (r.w - side) * 0.5,
                    r.y + (r.h - side) * 0.5,
                    side,
                    side,
                );
                // SAFETY: cached bitmap belongs to this UI device and draw scope.
                unsafe {
                    self.dc.DrawBitmap(
                        logo,
                        Some(&rect(target)),
                        1.,
                        D2D1_INTERPOLATION_MODE_HIGH_QUALITY_CUBIC,
                        None,
                        None,
                    );
                }
            }
            Face::Speed => self.text(r, &n.label, 13., fg, true, true)?,
            Face::PlaylistIcon => self.media_icon(r, Some(Button::Playlist.into()), fg)?,
            Face::Divider => self.shape(r, 0., c.border, 0.29, 0.),
            Face::Badge => {
                self.shape(r, 4., c.shadow, 0.15, 0.);
                self.shape(r, 4., c.border, 0.60, 0.85);
                self.text(r, &n.label, 10.5, fg, true, true)?
            }
            Face::Track => {
                let radio = Rect::new(r.x + 10., r.y + 7., 18., 18.);
                if n.action == Some(Action::Menu(Menu::Output)) {
                    self.text(radio, "\u{e713}", 17., fg, true, false)?
                } else {
                    self.radio(radio, n.selected);
                }
                self.text(
                    Rect::new(r.x + 48., r.y, r.w - 60., r.h),
                    &n.label,
                    sz,
                    fg,
                    false,
                    true,
                )?
            }
            Face::Chapter => self.aligned_text(
                r,
                &n.label,
                sz,
                c.muted,
                DWRITE_TEXT_ALIGNMENT_TRAILING,
                false,
            )?,
            Face::Text(size, center, bold) => self.text(
                r,
                &n.label,
                *size,
                if u.stage == Stage::Error && kind == Kind::Home && *bold {
                    c.error
                } else if *bold {
                    c.text
                } else {
                    c.muted
                },
                *center,
                *bold,
            )?,
            Face::Icon(_)
                if wide
                    && matches!(
                        n.action,
                        Some(Action::Button(Button::Back | Button::Forward))
                    ) =>
            {
                self.jump(r, n.action == Some(Button::Back.into()), fg)?
            }
            Face::Icon(_)
                if wide
                    && matches!(
                        n.action,
                        Some(Action::Button(
                            Button::Audio | Button::Subtitles | Button::Playlist
                        ))
                    ) =>
            {
                self.media_icon(r, n.action, fg)?
            }
            Face::Icon(_) if primary => {
                let icon = if wide_play { r.inset(3.) } else { r };
                self.play_pause(icon, self.feedback.pause, fg)?
            }
            Face::Icon(_)
                if liquid
                    && matches!(
                        n.action,
                        Some(Action::Button(Button::Previous | Button::Next))
                    )
                    && a.get(Key::Icons) != 1 =>
            {
                self.skip(r, n.action == Some(Button::Previous.into()), true, fg)?
            }
            Face::Icon(_) if liquid && n.action == Some(Button::Fullscreen.into()) => {
                self.corners(r, u.fullscreen, fg)
            }
            Face::Icon(g) => self.text(
                r,
                &g.to_string(),
                if kind == Kind::Title || kind == Kind::Popup && n.action.is_some() {
                    13.
                } else if primary || liquid || kind == Kind::Popup {
                    19.
                } else {
                    16.
                },
                fg,
                true,
                false,
            )?,
            Face::Pill(_) => self.text(r, &n.label, sz, fg, true, true)?,
            Face::Row(value) => {
                let vw = if value.is_empty() {
                    0.
                } else if value == "›" {
                    24.
                } else {
                    (r.w * 0.48).min(242.)
                };
                let x = if n.selected {
                    self.text(
                        Rect::new(r.x + 5., r.y, 22., r.h),
                        "\u{e73e}",
                        12.,
                        c.selected,
                        true,
                        false,
                    )?;
                    29.
                } else {
                    12.
                };
                self.text(
                    Rect::new(r.x + x, r.y, r.w - x - vw - 8., r.h),
                    &n.label,
                    sz,
                    if n.action.is_none() { c.disabled } else { fg },
                    false,
                    n.selected,
                )?;
                self.text(
                    Rect::new(r.x + r.w - vw - 3., r.y, vw, r.h),
                    value,
                    if value == "›" { 21. } else { sz },
                    c.muted,
                    true,
                    false,
                )?;
            }
            Face::Swatch(v) => self.shape(r, 1., *v, 0.55, 0.),
            Face::Slider(progress, markers, buffer) => {
                let seek = n.action == Some(Action::Seek);
                let thickness = if seek {
                    a.number(Key::Rail)
                } else if wide {
                    4.
                } else if liquid {
                    6.
                } else {
                    3.
                };
                let mid = r.y + r.h / 2.;
                let mut rail = Rect::new(r.x, mid - thickness / 2., r.w, thickness);
                let rad = if a.on(Key::Rounded) {
                    thickness / 2.
                } else {
                    0.
                };
                self.shape(rail, rad, c.text, if wide { 0.4 } else { 0.24 }, 0.);
                if let Some(f) = buffer {
                    rail.w = r.w * f.clamp(0., 1.);
                    self.shape(rail, rad, c.text, 0.30, 0.)
                }
                rail.w = r.w * progress.clamp(0., 1.);
                let tint = if seek { c.seek } else { c.volume };
                self.shape(rail, rad, tint, 1., 0.);
                if wide && seek && rail.w > rad && rail.w < r.w - rad {
                    self.shape(
                        Rect::new(rail.x + rail.w - rad, rail.y, rad, thickness),
                        0.,
                        tint,
                        1.,
                        0.,
                    );
                }
                for f in markers {
                    if wide {
                        let x = f * r.w;
                        if x > 3. && x < r.w - 3. {
                            self.shape(
                                Rect::new(r.x + x - 1.5, rail.y, 3., thickness),
                                0.,
                                c.glass,
                                0.9,
                                0.,
                            );
                        }
                    } else if (0.0..=1.).contains(f) {
                        self.shape(
                            Rect::new(r.x + f * r.w, rail.y - 2., 2., thickness + 4.),
                            1.,
                            c.text,
                            0.9,
                            0.,
                        )
                    }
                }
                if wide && hot == 0. && down == 0. && !focus && !(seek && u.preview.is_some()) {
                    return Ok(());
                }
                let d = if seek {
                    a.number(Key::Thumb)
                } else if liquid {
                    13.
                } else {
                    8.
                } + 3. * hot.max(down);
                if liquid {
                    self.shape(
                        Rect::new(
                            r.x + rail.w - d / 2. - 0.7,
                            mid - d / 2. - 0.7,
                            d + 1.4,
                            d + 1.4,
                        ),
                        d,
                        c.accent,
                        1.,
                        0.,
                    );
                }
                self.shape(
                    Rect::new(r.x + rail.w - d / 2., mid - d / 2., d, d),
                    d / 2.,
                    c.text,
                    1.,
                    0.,
                );
            }
        }
        Ok(())
    }
}
