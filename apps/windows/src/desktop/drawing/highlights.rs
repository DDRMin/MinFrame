//! Small translucent highlights over the retained panel backdrop. The brushes
//! belong to the UI device, so a hover never creates another blur or surface.
use super::*;

pub(super) struct Highlights {
    face: ID2D1LinearGradientBrush,
    rim: ID2D1LinearGradientBrush,
}

impl Highlights {
    fn new(dc: &ID2D1RenderTarget) -> Result<Self> {
        let brush = |stops: &[(f32, u32, f32)]| {
            let colors: Vec<_> = stops
                .iter()
                .map(|&(position, rgb, alpha)| D2D1_GRADIENT_STOP {
                    position,
                    color: color(rgb, alpha),
                })
                .collect();
            // SAFETY: Direct2D copies the stops. The brush retains the collection
            // on the same device as the painter's solid brush.
            unsafe {
                let stops = dc.CreateGradientStopCollection(
                    &colors,
                    D2D1_GAMMA_2_2,
                    D2D1_EXTEND_MODE_CLAMP,
                )?;
                dc.CreateLinearGradientBrush(
                    &D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                        startPoint: Vector2::default(),
                        endPoint: Vector2 { X: 0., Y: 1. },
                    },
                    None,
                    &stops,
                )
            }
        };
        Ok(Self {
            face: brush(&[
                (0., 0xffffff, 0.27),
                (0.17, 0xf1f9ff, 0.11),
                (0.49, 0xeaf6ff, 0.025),
                (0.74, 0x071426, 0.09),
                (1., 0xc8ebff, 0.20),
            ])?,
            rim: brush(&[
                (0., 0xffffff, 0.94),
                (0.26, 0xf0faff, 0.40),
                (0.49, 0xcce6ff, 0.10),
                (0.73, 0xe3f6ff, 0.25),
                (1., 0xffffff, 0.78),
            ])?,
        })
    }
}

impl Canvas<'_> {
    pub(super) fn highlight(&self, r: Rect, radius: f32, hot: f32, down: f32, selected: f32) {
        let strength = (hot + down + selected).min(1.);
        if strength <= 0. || r.w < 2. || r.h < 2. {
            return;
        }
        let c = self.c;
        let radius = radius.min(r.w.min(r.h) * 0.5);
        let brushes = self
            .glass_feedback
            .then(|| {
                self.painter
                    .highlights
                    .get_or_init(|| {
                        Highlights::new(self.dc)
                            .inspect_err(|e| eprintln!("event=highlight_fallback error={e:?}"))
                            .ok()
                    })
                    .as_ref()
            })
            .flatten();
        let Some(brushes) = brushes else {
            self.shape(r, radius, c.selected, selected * 0.38, 0.);
            self.shape(
                r,
                radius,
                if down > 0. { c.pressed } else { c.hover },
                0.14 * (hot + down),
                0.,
            );
            return;
        };

        let shadow = self.a.number(Key::Shadow) / 100.;
        self.shape(
            Rect { y: r.y + 0.8, ..r },
            radius,
            c.shadow,
            strength * shadow * 0.8,
            1.2,
        );
        self.shape(r, radius, c.hover, 0.10 * hot * (1. - selected), 0.);
        self.shape(r, radius, c.accent, 0.32 * selected + 0.14 * down, 0.);
        self.shape(r, radius, c.shadow, 0.13 * down, 0.);

        let tile = D2D1_ROUNDED_RECT {
            rect: rect(r),
            radiusX: radius,
            radiusY: radius,
        };
        let point = |x, y| Vector2 {
            X: r.x + x * r.w,
            Y: r.y + y * r.h,
        };
        // SAFETY: only the UI thread uses these device-local brushes. Each
        // draw sets its own geometry and opacity before submitting the tile.
        unsafe {
            brushes.face.SetStartPoint(point(0.5, 0.));
            brushes.face.SetEndPoint(point(0.5, 1.));
            brushes.face.SetOpacity(strength * (1. - 0.5 * down));
            self.dc.FillRoundedRectangle(&tile, &brushes.face);
            if self.a.on(Key::Rim) {
                brushes.rim.SetStartPoint(point(0.24, 0.04));
                brushes.rim.SetEndPoint(point(0.76, 0.96));
                brushes.rim.SetOpacity(strength * (0.78 + 0.22 * selected));
                self.dc
                    .DrawRoundedRectangle(&tile, &brushes.rim, 0.85, None);
            }
        }
    }
}
