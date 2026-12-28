//! Native control art. Widget geometry is shared with keyboard navigation and UIA.
use super::*;

impl Canvas<'_> {
    pub(super) fn jump(&mut self, r: Rect, back: bool, ink: u32) -> Result<()> {
        let x = r.x + r.w / 2.;
        let y = r.y + r.h / 2.;
        let dir = if back { -1. } else { 1. };
        let point = |dx: f32, dy: f32| Vector2 {
            X: x + dx * dir,
            Y: y + dy,
        };
        // SAFETY: the closed sink and path belong to this device factory.
        // No draw resources outlive the synchronous DrawGeometry call.
        unsafe {
            let path = self.dc.GetFactory()?.CreatePathGeometry()?;
            let sink = path.Open()?;
            sink.BeginFigure(point(-9., -2.), D2D1_FIGURE_BEGIN_HOLLOW);
            sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                point1: point(-5., -10.),
                point2: point(4., -10.),
                point3: point(8.5, -3.),
            });
            sink.EndFigure(D2D1_FIGURE_END_OPEN);
            sink.BeginFigure(point(8.5, -9.), D2D1_FIGURE_BEGIN_HOLLOW);
            sink.AddLine(point(8.5, -3.));
            sink.AddLine(point(2.5, -3.));
            sink.EndFigure(D2D1_FIGURE_END_OPEN);
            sink.Close()?;
            let brush = &self.painter.brush;
            brush.SetColor(&color(ink, 1.));
            self.dc.DrawGeometry(&path, brush, 1.8, None);
        }
        self.text(
            Rect::new(x - 12., y - 4., 24., 14.),
            self.a.value(Key::Seek),
            12.,
            ink,
            true,
            true,
        )
    }
    pub(super) fn media_icon(&self, r: Rect, action: Option<Action>, ink: u32) -> Result<()> {
        let x = r.x + r.w / 2.;
        let y = r.y + r.h / 2.;
        if action == Some(Button::Playlist.into()) {
            for (dy, width) in [(-6., 15.), (0., 15.), (6., 7.)] {
                self.shape(
                    Rect::new(x - 7.5, y + dy - 0.7, width, 1.4),
                    0.7,
                    ink,
                    1.,
                    0.,
                );
            }
            return self.skip(Rect::new(x + 1., y + 2., 7., 7.), false, false, ink);
        }
        self.shape(Rect::new(x - 8.5, y - 6.5, 17., 13.), 2.5, ink, 1., 1.3);
        if action == Some(Button::Audio.into()) {
            for (i, height) in [4., 8., 5., 9., 3.].into_iter().enumerate() {
                self.shape(
                    Rect::new(x - 6.3 + 2.85 * i as f32, y - height / 2., 1.25, height),
                    0.6,
                    ink,
                    1.,
                    0.,
                );
            }
        } else {
            for (dx, dy, width) in [(-6., 0., 8.), (3., 0., 3.), (-6., 3., 4.), (-1., 3., 7.)] {
                self.shape(Rect::new(x + dx, y + dy, width, 1.25), 0.6, ink, 1., 0.);
            }
        }
        Ok(())
    }
    /// Two clockwise paths share a small overlap at the play endpoint.
    /// Interpolate the corner tangents too, so the tip opens into a round bar.
    pub(super) fn play_pause(&self, r: Rect, t: f32, ink: u32) -> Result<()> {
        let scale = (r.h / 36.).clamp(0.78, 1.06) * (1. - 0.2 * t * (1. - t));
        let point = |x: f32, y: f32, px: f32, py: f32| Vector2 {
            X: r.x + r.w * 0.5 + scale * (x + (px - x) * t),
            Y: r.y + r.h * 0.5 + scale * (y + (py - y) * t),
        };
        // SAFETY: synchronous fill with one closed, locally owned geometry.
        // Winding fill joins the touching contours without an antialiasing seam.
        unsafe {
            let path = self.dc.GetFactory()?.CreatePathGeometry()?;
            let sink = path.Open()?;
            sink.SetFillMode(D2D1_FILL_MODE_WINDING);
            let corner = |point1, point2| {
                sink.AddQuadraticBezier(&D2D1_QUADRATIC_BEZIER_SEGMENT { point1, point2 })
            };
            sink.BeginFigure(point(-9., -8., -8., -7.5), D2D1_FIGURE_BEGIN_FILLED);
            corner(point(-9., -13., -8., -10.), point(-4.5, -10.5, -5.5, -10.));
            sink.AddLine(point(1., -7.25, -4.8, -10.));
            corner(point(1., -7.25, -2.3, -10.), point(1., -7.25, -2.3, -7.5));
            sink.AddLine(point(1., 7.25, -2.3, 7.5));
            corner(point(1., 7.25, -2.3, 10.), point(1., 7.25, -4.8, 10.));
            sink.AddLine(point(-4.5, 10.5, -5.5, 10.));
            corner(point(-9., 13., -8., 10.), point(-9., 8., -8., 7.5));
            sink.EndFigure(D2D1_FIGURE_END_CLOSED);

            sink.BeginFigure(point(-1., -8.43, 2.3, -7.5), D2D1_FIGURE_BEGIN_FILLED);
            corner(point(-1., -8.43, 2.3, -10.), point(-1., -8.43, 4.8, -10.));
            sink.AddLine(point(9., -2.5, 5.5, -10.));
            corner(point(11.2, -1.2, 8., -10.), point(11.2, 0., 8., -7.5));
            sink.AddLine(point(11.2, 0., 8., 7.5));
            corner(point(11.2, 1.2, 8., 10.), point(9., 2.5, 5.5, 10.));
            sink.AddLine(point(-1., 8.43, 4.8, 10.));
            corner(point(-1., 8.43, 2.3, 10.), point(-1., 8.43, 2.3, 7.5));
            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
            sink.Close()?;
            let brush = &self.painter.brush;
            brush.SetColor(&color(ink, 1.));
            self.dc.FillGeometry(&path, brush, None);
        }
        Ok(())
    }

    pub(super) fn skip(&self, r: Rect, back: bool, bar: bool, ink: u32) -> Result<()> {
        let dir = if back { -1. } else { 1. };
        let cx = r.x + r.w / 2.;
        let cy = r.y + r.h / 2.;
        let half = if bar {
            8.
        } else if self.a.wide() {
            (r.h * 0.5).min(10.5)
        } else {
            9.
        };
        let point = |x: f32, y: f32| Vector2 {
            X: cx + x * dir,
            Y: cy + y,
        };
        // SAFETY: the factory and path are owned until this synchronous fill completes.
        unsafe {
            let path = self.dc.GetFactory()?.CreatePathGeometry()?;
            let sink = path.Open()?;
            sink.BeginFigure(point(-half, -half), D2D1_FIGURE_BEGIN_FILLED);
            sink.AddLine(point(half - 1., 0.));
            sink.AddLine(point(-half, half));
            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
            sink.Close()?;
            let brush = &self.painter.brush;
            brush.SetColor(&color(ink, 1.));
            self.dc.FillGeometry(&path, brush, None);
        }
        if bar {
            self.shape(
                Rect::new(cx + 7.5 * dir - 1., cy - 8., 2., 16.),
                1.,
                ink,
                1.,
                0.,
            )
        }
        Ok(())
    }
    pub(super) fn corners(&self, r: Rect, full: bool, ink: u32) {
        if self.a.wide() {
            let x = r.x + r.w / 2.;
            let y = r.y + r.h / 2.;
            let delta = if full { 1.5 } else { 6.8 };
            let length = if full { -7. } else { 7. };
            for sign in [-1., 1.] {
                let dx = x + sign * delta;
                let dy = y - sign * delta;
                let v = length * sign;
                self.shape(
                    Rect::new(dx - v.max(0.) - 0.6, dy - 0.6, 8.2, 1.2),
                    0.6,
                    ink,
                    1.,
                    0.,
                );
                self.shape(
                    Rect::new(dx - 0.6, dy + v.min(0.) - 0.6, 1.2, 8.2),
                    0.6,
                    ink,
                    1.,
                    0.,
                );
                // SAFETY: the device context and brush are retained by the current draw pass.
                unsafe {
                    let brush = &self.painter.brush;
                    brush.SetColor(&color(ink, 1.));
                    self.dc.DrawLine(
                        Vector2 { X: dx, Y: dy },
                        Vector2 {
                            X: dx - v,
                            Y: dy + v,
                        },
                        brush,
                        1.4,
                        None,
                    );
                }
            }
            return;
        }
        for dx in [-1., 1.] {
            for dy in [-1., 1.] {
                let v = if full { 3. } else { 8. };
                let x = r.x + r.w / 2.;
                let y = r.y + r.h / 2.;
                self.shape(
                    Rect::new(x + dx * 5.5 - 3.3, y + dy * v - 0.8, 6.6, 1.6),
                    0.8,
                    ink,
                    1.,
                    0.,
                );
                self.shape(
                    Rect::new(x + dx * v - 0.8, y + dy * 5.5 - 3.3, 1.6, 6.6),
                    0.8,
                    ink,
                    1.,
                    0.,
                );
            }
        }
    }
    pub(super) fn pause(&self, r: Rect, ink: u32) {
        let h = (r.h * 0.43).min(21.);
        for dx in [-0.40, 0.10] {
            self.shape(
                Rect::new(r.x + r.w / 2. + dx * h, r.y + (r.h - h) / 2., h * 0.3, h),
                h * 0.09,
                ink,
                1.,
                0.,
            );
        }
    }
    pub(super) fn ring(&self, r: Rect) {
        let size = r.h.min(r.w);
        let r = Rect::new(r.x + (r.w - size) / 2., r.y + (r.h - size) / 2., size, size).inset(1.);
        self.shape(r, size, self.c.accent, 0.09, 0.);
        if self.a.on(Key::Rim) {
            for k in 1..=6 {
                self.shape(r, size, self.c.accent, 0.045, (k * 2) as f32)
            }
        }
        self.shape(r, size, self.c.accent, 1., 1.7);
        self.shape(r.inset(0.6), size, self.c.text, 0.44, 0.7)
    }
    pub(super) fn radio(&self, r: Rect, selected: bool) {
        let c = self.c;
        if selected {
            self.shape(r, r.w, c.accent, 1., 0.);
            self.shape(r.inset(r.w * 0.28), r.w, c.text, 1., 0.)
        }
        self.shape(r, r.w, c.text, 0.60, 1.2)
    }
    fn gradient(&self, r: Rect, radius: f32, colors: [u32; 3], diagonal: bool) -> Result<()> {
        // SAFETY: fixed stops and brush are owned for this synchronous fill.
        unsafe {
            let dc: &ID2D1RenderTarget = self.dc;
            let stops = dc.CreateGradientStopCollection(
                &[
                    D2D1_GRADIENT_STOP {
                        position: 0.,
                        color: color(colors[0], 1.),
                    },
                    D2D1_GRADIENT_STOP {
                        position: 0.55,
                        color: color(colors[1], 1.),
                    },
                    D2D1_GRADIENT_STOP {
                        position: 1.,
                        color: color(colors[2], 1.),
                    },
                ],
                D2D1_GAMMA_2_2,
                D2D1_EXTEND_MODE_CLAMP,
            )?;
            let brush = dc.CreateLinearGradientBrush(
                &D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                    startPoint: Vector2 { X: r.x, Y: r.y },
                    endPoint: Vector2 {
                        X: if diagonal { r.x + r.w } else { r.x },
                        Y: r.y + r.h,
                    },
                },
                None,
                &stops,
            )?;
            dc.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: rect(r),
                    radiusX: radius,
                    radiusY: radius,
                },
                &brush,
            )
        }
        Ok(())
    }
    fn art(&self, r: Rect, index: usize) -> Result<()> {
        let (bg, crest, shade) = match index {
            0 => (0x070e21, 0x4b74bf, 0x101d3a),
            1 => (0xc4ddf8, 0xf2fbff, 0x75aae5),
            2 => (0x010203, 0x33383f, 0x07080a),
            _ => (0x061934, 0x50b2ff, 0x0440db),
        };
        self.gradient(r, 5., [bg, shade, bg], true)?;
        let point = |x: f32, y: f32| Vector2 {
            X: r.x + x * r.w,
            Y: r.y + y * r.h,
        };
        // SAFETY: paths have a matched open/close and are filled by this device only.
        unsafe {
            let factory = self.dc.GetFactory()?;
            for i in 0..5 {
                let t = i as f32 * 0.105;
                let path = factory.CreatePathGeometry()?;
                let sink = path.Open()?;
                sink.BeginFigure(point(0.03, 0.98), D2D1_FIGURE_BEGIN_FILLED);
                sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                    point1: point(0.42, 0.72 + t),
                    point2: point(0.45, 0.02 + t),
                    point3: point(0.64 + t * 0.4, 0.14 + t),
                });
                sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                    point1: point(0.81 + t * 0.2, 0.19 + t),
                    point2: point(0.99 - t * 0.5, 0.72),
                    point3: point(0.76 - t * 0.3, 0.98),
                });
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                sink.Close()?;
                let b = &self.painter.brush;
                b.SetColor(&color(if i % 2 == 0 { shade } else { bg }, 0.95));
                self.dc.FillGeometry(&path, b, None);
                b.SetColor(&color(crest, 0.54));
                self.dc.DrawGeometry(&path, b, 0.8, None);
            }
        }
        Ok(())
    }
    fn preview(&mut self, r: Rect, u: &Ui) -> Result<()> {
        let c = self.c;
        if u.playing() && !u.policy.no_blur {
            // SAFETY: replace only the preview opening with transparent pixels.
            // The retained video visual is underneath this ink surface.
            unsafe {
                let dc = self.dc;
                let b = &self.painter.brush;
                let previous = dc.GetPrimitiveBlend();
                dc.SetPrimitiveBlend(D2D1_PRIMITIVE_BLEND_COPY);
                b.SetColor(&color(0, 0.));
                dc.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: rect(r),
                        radiusX: 9.,
                        radiusY: 9.,
                    },
                    b,
                );
                dc.SetPrimitiveBlend(previous);
            }
        } else {
            self.gradient(r, 9., [0x122e53, 0xa97464, 0x0b2039], true)?;
            self.text(
                Rect::new(r.x, r.y + r.h * 0.31, r.w, 28.),
                "MinFrame",
                20.,
                0xffffff,
                true,
                true,
            )?
        }
        self.shape(r, 9., c.border, 0.33, 1.);
        let layout = self.a.get(Key::Layout);
        let (bar, rad) = preview_bar(r, self.a);
        let width = bar.w;
        let size = bar.h - 10.;
        let material = u.policy.material(self.a, false);
        let alpha = if material == Material::Solid {
            1.
        } else {
            (self.a.number(Key::Opacity) / 100.).max(if material == Material::Translucent {
                0.72
            } else {
                0.24
            })
        };
        self.shape(bar, rad, c.glass, alpha, 0.);
        self.shape(bar, rad, c.border, 0.56, 1.);
        let center = Rect::new(bar.x + (bar.w - size) / 2., bar.y + 5., size, size);
        if self.a.wide() {
            let track = Rect::new(bar.x + 13., bar.y + 6., bar.w - 26., 2.);
            self.shape(track, 1., c.text, 0.36, 0.);
            self.shape(
                Rect {
                    w: track.w * 0.4,
                    ..track
                },
                1.,
                c.seek,
                1.,
                0.,
            );
        } else {
            self.ring(center);
        }
        self.pause(center, c.text);
        for (i, g) in [
            (0.11, "\u{e767}"),
            (0.3, "\u{e892}"),
            (0.7, "\u{e893}"),
            (0.89, "\u{e740}"),
        ] {
            if self.a.wide() && (0.2..0.8).contains(&i) {
                self.jump(
                    Rect::new(bar.x + i * width - 12., bar.y + 3., 24., bar.h),
                    i < 0.5,
                    c.text,
                )?;
                continue;
            }
            if layout == 3 && (0.2..0.8).contains(&i) {
                continue;
            }
            self.text(
                Rect::new(bar.x + i * width - 10., bar.y, 20., bar.h),
                g,
                15.,
                c.text,
                true,
                false,
            )?
        }
        Ok(())
    }
    pub(super) fn widget(
        &mut self,
        n: &Node,
        widget: &Widget,
        u: &Ui,
        hot: f32,
        down: f32,
    ) -> Result<()> {
        let r = n.rect;
        let c = self.c;
        let selected = n.selected;
        let label = &n.label;
        let active = hot.max(down);
        let pill = |r: Rect| self.shape(r, 7., c.accent, 0.12 * active, 0.);
        match *widget {
            Widget::Card => {
                self.shape(r, 10., c.surface, 1., 0.);
                self.shape(r, 10., c.text, 0.025, 0.);
                self.shape(r, 10., c.border, 0.19, 1.)
            }
            Widget::Sidebar => {
                self.shape(r, 0., c.surface, 1., 0.);
                self.shape(
                    Rect::new(r.x + r.w - 1., r.y, 1., r.h),
                    0.,
                    c.text,
                    0.18,
                    0.,
                )
            }
            Widget::Link(icon) => {
                if selected {
                    self.shape(r, 8., c.accent, 0.31, 0.);
                    self.shape(r, 8., c.accent, 1., 1.)
                }
                pill(r);
                self.text(
                    Rect::new(r.x + 10., r.y, 21., r.h),
                    &icon.to_string(),
                    15.,
                    c.text,
                    true,
                    false,
                )?;
                self.text(
                    Rect::new(r.x + 40., r.y, r.w - 44., r.h),
                    label,
                    12.,
                    c.text,
                    false,
                    selected,
                )?
            }
            Widget::Dot(v) => {
                let d = (r.w - 4.).min(26.);
                let dot = Rect::new(r.x + (r.w - d) / 2., r.y + (r.h - d) / 2., d, d);
                if v == 0 {
                    self.gradient(dot, d, [0xff6767, 0x8ff082, 0x635dff], true)?;
                } else {
                    self.shape(dot, d, v, 1., 0.)
                }
                self.shape(
                    dot,
                    d,
                    c.text,
                    if selected || active > 0. { 0.96 } else { 0.22 },
                    if selected { 1.8 } else { 1. },
                )
            }
            Widget::Radio => {
                pill(r);
                self.radio(Rect::new(r.x + 3., r.y + 4., 13., 13.), selected);
                self.text(
                    Rect::new(r.x + 23., r.y, r.w - 25., r.h),
                    label,
                    11.,
                    c.text,
                    false,
                    false,
                )?
            }
            Widget::Switch(_, hint) => {
                pill(r);
                let track = Rect::new(r.x + r.w - 39., r.y + r.h / 2. - 9., 38., 19.);
                self.shape(
                    track,
                    10.,
                    if selected { c.accent } else { c.muted },
                    if selected { 0.96 } else { 0.23 },
                    0.,
                );
                self.shape(track, 10., c.border, 0.4, 1.);
                self.shape(
                    Rect::new(
                        track.x + if selected { 20. } else { 3. },
                        track.y + 2.,
                        15.,
                        15.,
                    ),
                    8.,
                    c.text,
                    1.,
                    0.,
                );
                self.text(
                    Rect::new(r.x, r.y + 1., r.w - 45., r.h * 0.52),
                    label,
                    12.,
                    c.text,
                    false,
                    true,
                )?;
                self.text(
                    Rect::new(r.x, r.y + r.h * 0.47, r.w - 42., r.h * 0.50),
                    hint,
                    10.5,
                    c.muted,
                    false,
                    false,
                )?
            }
            Widget::Level(k) => {
                let pos = self.a.level(k);
                let track = Rect::new(r.x + 4., r.y + r.h / 2. - 2., r.w - 8., 4.);
                self.shape(track, 2., c.text, 0.28, 0.);
                self.shape(
                    Rect {
                        w: track.w * pos,
                        ..track
                    },
                    2.,
                    c.accent,
                    1.,
                    0.,
                );
                let knob =
                    Rect::new(track.x + track.w * pos - 6., track.y - 4., 12., 12.).inset(-active);
                self.shape(knob, 9., c.text, 1., 0.);
                self.shape(knob, 9., c.accent, 1., 1.2)
            }
            Widget::Segment | Widget::Customize => {
                let button = matches!(widget, Widget::Customize);
                self.shape(
                    r,
                    6.,
                    if selected { c.accent } else { c.text },
                    if selected { 0.50 } else { 0.07 },
                    0.,
                );
                self.shape(
                    r,
                    6.,
                    c.border,
                    if selected || button { 0.48 } else { 0.21 },
                    1.,
                );
                pill(r);
                if button {
                    self.text(
                        Rect::new(r.x + 15., r.y, 24., r.h),
                        "\u{e713}",
                        15.,
                        c.text,
                        true,
                        false,
                    )?
                }
                self.text(r, label, if button { 12. } else { 10. }, c.text, true, true)?
            }
            Widget::Option(k, i, detail) => {
                self.shape(r, 7., c.text, 0.039 + 0.08 * active, 0.);
                self.shape(
                    r,
                    7.,
                    if selected { c.accent } else { c.border },
                    if selected { 1. } else { 0.28 },
                    if selected { 2. } else { 1. },
                );
                let info = !detail.is_empty() && r.h >= 60. && r.w >= 82.;
                let thumb = Rect::new(
                    r.x + 3.,
                    r.y + 3.,
                    r.w - 6.,
                    r.h - if info { 39. } else { 27. },
                );
                match k {
                    Key::Theme => self.art(thumb, i)?,
                    Key::Material => {
                        let colors = match i {
                            0 => [0x172430, 0x4577a0, 0x18222e],
                            1 => [0x244971, 0x936f64, 0x244668],
                            2 => [0x101724, 0x5a6976, 0x111a24],
                            _ => [c.surface, c.surface, c.surface],
                        };
                        self.gradient(thumb, 5., colors, true)?;
                        if i == 1 {
                            self.shape(thumb, 5., c.text, 0.36, 0.7)
                        }
                    }
                    _ => {
                        let width = thumb.w * [0.72, 0.94, 0.52, 0.36, 1.][i];
                        let rail = Rect::new(
                            thumb.x + (thumb.w - width) / 2.,
                            thumb.y + thumb.h * 0.66,
                            width,
                            5.,
                        );
                        self.shape(rail, 2., c.muted, 0.6, 0.);
                        self.shape(
                            Rect {
                                w: width * 0.58,
                                ..rail
                            },
                            2.,
                            if i == 4 { c.text } else { c.accent },
                            1.,
                            0.,
                        );
                        if i != 4 {
                            self.shape(
                                Rect::new(rail.x + width * 0.58 - 2., rail.y - 0.5, 6., 6.),
                                3.,
                                c.text,
                                1.,
                                0.,
                            );
                        }
                    }
                }
                let y = thumb.y + thumb.h + 1.;
                self.text(
                    Rect::new(r.x + 2., y, r.w - 4., 19.),
                    label,
                    if r.w < 51. {
                        9.
                    } else if r.w < 85. {
                        10.
                    } else {
                        11.5
                    },
                    c.text,
                    true,
                    true,
                )?;
                if info {
                    self.text(
                        Rect::new(r.x + 2., y + 17., r.w - 4., 15.),
                        detail,
                        9.5,
                        c.muted,
                        true,
                        false,
                    )?
                }
                if selected {
                    let check = Rect::new(r.x + r.w - 21., r.y + 5., 16., 16.);
                    self.shape(check, 8., c.text, 1., 0.);
                    self.text(check, "\u{e73e}", 10., c.bg, true, true)?
                }
            }
            Widget::Preview => self.preview(r, u)?,
        }
        Ok(())
    }
}
