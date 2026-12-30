//! One transparent wave crest shared by three compositor-driven visuals.
use super::*;
use crate::desktop::drawing::color;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows_numerics::Vector2;

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Ripple {
    logo: Rect,
    accent: u32,
    period_ms: u32,
}

#[test]
fn wave_only_runs_during_loading_with_full_motion() {
    let mut ui = Ui::new(Appearance::fresh(), Policy::default());
    ui.layout(626., 380.);
    let enabled = |ui: &Ui| Ripple::for_panel(&ui.frame.panels[0], ui).is_some();
    assert!(!enabled(&ui));
    ui.stage = Stage::Loading;
    ui.layout(626., 380.);
    assert!(enabled(&ui));
    assert!(Ripple::for_panel(&ui.frame.panels[1], &ui).is_none());
    for mode in [2, 3] {
        ui.a.set(Key::Motion, mode);
        assert!(!enabled(&ui));
    }
    ui.a.set(Key::Motion, 1);
    for policy in [
        Policy {
            no_motion: true,
            ..Default::default()
        },
        Policy {
            contrast: true,
            ..Default::default()
        },
        Policy {
            battery: true,
            ..Default::default()
        },
    ] {
        ui.policy = policy;
        assert!(!enabled(&ui));
    }
}

impl Ripple {
    pub(super) fn for_panel(panel: &Panel, ui: &Ui) -> Option<Self> {
        if panel.kind != Kind::Home
            || ui.stage != Stage::Loading
            || ui.policy.battery
            || ui.a.get(Key::Motion) == 2
        {
            return None;
        }
        let period_ms = ui.policy.duration(&ui.a, 1650);
        if period_ms == 0 {
            return None;
        }
        let logo = panel.nodes.iter().find(|n| n.face == Face::Brand)?.rect;
        Some(Self {
            logo,
            period_ms,
            accent: Palette::new(&ui.a, ui.policy).accent,
        })
    }

    pub(super) fn visual(
        self,
        device: &IDCompositionDevice,
        factory: &IDCompositionSurfaceFactory,
        scale: f32,
    ) -> Result<IDCompositionVisual> {
        let r = self.logo;
        let half = Vector2 {
            X: r.h * 2.5 * scale,
            Y: r.h * scale,
        };
        let period = self.period_ms as f64 / 1000.;
        // SAFETY: the group retains the visuals and their shared surface on
        // this session's device. Detaching Home removes all repeating curves.
        unsafe {
            let surface = factory.CreateSurface(
                (half.X * 2.).ceil() as u32,
                (half.Y * 2.).ceil() as u32,
                DXGI_FORMAT_B8G8R8A8_UNORM,
                DXGI_ALPHA_MODE_PREMULTIPLIED,
            )?;
            draw_crest(&surface, half, self.accent)?;
            let group = device.CreateVisual()?;
            group.SetOffsetX2((r.x + r.w * 0.5) * scale - half.X)?;
            group.SetOffsetY2((r.y + r.h * 0.5) * scale - half.Y)?;
            for i in 0..3 {
                let wave = device.CreateVisual()?;
                wave.SetContent(&surface)?;
                let offset = period * f64::from(i) / 3.;
                let growth = device.CreateScaleTransform()?;
                growth.SetCenterX2(half.X)?;
                growth.SetCenterY2(half.Y)?;
                growth.SetScaleX(&curve(device, offset, period, Some(0.34))?)?;
                growth.SetScaleY(&curve(device, offset, period, Some(0.69))?)?;
                wave.SetTransform(&growth)?;
                let fade = device.CreateEffectGroup()?;
                fade.SetOpacity(&curve(device, offset, period, None)?)?;
                wave.SetEffect(&fade)?;
                group.AddVisual(&wave, false, None)?;
            }
            Ok(group)
        }
    }
}

fn curve(
    device: &IDCompositionDevice,
    offset: f64,
    period: f64,
    start: Option<f32>,
) -> Result<IDCompositionAnimation> {
    let t = period as f32;
    // SAFETY: positive period, monotonically increasing offsets. The repeat
    // covers only the wave, excluding the initial stagger.
    unsafe {
        let animation = device.CreateAnimation()?;
        if offset > 0. {
            animation.AddCubic(0., start.unwrap_or(0.), 0., 0., 0.)?;
        }
        if let Some(start) = start {
            // Ease outward, slowing as the crest dissipates.
            let distance = 1. - start;
            animation.AddCubic(offset, start, 2. * distance / t, -distance / (t * t), 0.)?;
        } else {
            let rise = t * 0.06;
            let fall = t - rise;
            animation.AddCubic(offset, 0., 2. / rise, -1. / (rise * rise), 0.)?;
            animation.AddCubic(
                offset + period * 0.06,
                1.,
                -2. / fall,
                1. / (fall * fall),
                0.,
            )?;
        }
        animation.AddRepeat(offset + period, period)?;
        Ok(animation)
    }
}

fn draw_crest(surface: &IDCompositionSurface, half: Vector2, accent: u32) -> Result<()> {
    // SAFETY: draw once in atlas pixel coordinates. Release the borrowed
    // context before matching BeginDraw with EndDraw, including on errors.
    unsafe {
        let mut offset = POINT::default();
        let dc: ID2D1DeviceContext = surface.BeginDraw(None, &mut offset)?;
        dc.SetDpi(96., 96.);
        dc.Clear(None);
        let result = (|| {
            let stops = [
                (0., accent, 0.),
                (0.74, accent, 0.),
                (0.85, accent, 0.12),
                (0.89, 0x041931, 0.24),
                (0.916, accent, 0.46),
                (0.93, 0xbbefff, 0.8),
                (0.947, accent, 0.36),
                (1., accent, 0.),
            ]
            .map(|(position, rgb, alpha)| D2D1_GRADIENT_STOP {
                position,
                color: color(rgb, alpha),
            });
            let stops = ID2D1RenderTarget::CreateGradientStopCollection(
                &dc,
                &stops,
                D2D1_GAMMA_2_2,
                D2D1_EXTEND_MODE_CLAMP,
            )?;
            let center = Vector2 {
                X: offset.x as f32 + half.X,
                Y: offset.y as f32 + half.Y,
            };
            let brush = dc.CreateRadialGradientBrush(
                &D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES {
                    center,
                    gradientOriginOffset: Vector2::default(),
                    radiusX: half.X,
                    radiusY: half.Y,
                },
                None,
                &stops,
            )?;
            dc.FillEllipse(
                &D2D1_ELLIPSE {
                    point: center,
                    radiusX: half.X,
                    radiusY: half.Y,
                },
                &brush,
            );
            Ok(())
        })();
        drop(dc);
        result.and(surface.EndDraw())
    }
}
