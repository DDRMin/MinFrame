//! One retained DirectComposition branch per visible panel.
use super::{
    drawing::{Painter, rect},
    glass,
    window::Composition,
};
use player_core::ui::*;
use std::time::{Duration, Instant};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::{
            Direct2D::*,
            Direct3D::*,
            Direct3D11::*,
            DirectComposition::*,
            Dxgi::{Common::*, *},
        },
    },
    core::{Error, Interface, Result},
};
use windows_numerics::Matrix3x2;

/// Interpolate just the current interaction. No ticks after the trailing edge.
#[derive(Default)]
pub struct Feedback {
    previous: [Option<Action>; 3],
    current: [Option<Action>; 3],
    amount: f32,
}
impl Feedback {
    pub fn weight(&self, action: Option<Action>, index: usize) -> f32 {
        if action.is_none() {
            return 0.;
        }
        let old = f32::from(self.previous[index] == action);
        let new = f32::from(self.current[index] == action);
        old + (new - old) * self.amount
    }
}
struct Layer {
    group: IDCompositionVisual,
    surface: IDCompositionSurface,
    panel: Panel,
    scale: f32,
    style: Appearance,
    palette: Palette,
    states: [Option<Action>; 3],
    motion: bool,
    preview: Option<Material>,
    exit: Option<Instant>,
    feedback: Feedback,
    transition: Option<(Instant, u32)>,
}
#[derive(Default)]
pub struct Overlay {
    factory: Option<IDCompositionSurfaceFactory>,
    painter: Option<Painter>,
    layers: Vec<Layer>,
    menu: Option<Menu>,
}
fn factory(device: &IDCompositionDevice) -> Result<IDCompositionSurfaceFactory> {
    // SAFETY: own a separate UI device. No access to mpv's immediate context.
    unsafe {
        let mut gpu = None;
        D3D11CreateDevice(
            None,
            D3D_DRIVER_TYPE_HARDWARE,
            HMODULE::default(),
            D3D11_CREATE_DEVICE_BGRA_SUPPORT,
            None,
            D3D11_SDK_VERSION,
            Some(&mut gpu),
            None,
            None,
        )?;
        let dxgi: IDXGIDevice = gpu.ok_or_else(|| Error::from_hresult(E_FAIL))?.cast()?;
        let d2d = D2D1CreateDevice(&dxgi, None)?;
        device
            .cast::<IDCompositionDevice2>()?
            .CreateSurfaceFactory(&d2d)
    }
}
fn fade(device: &IDCompositionDevice, v: &IDCompositionVisual, ms: u32, enter: bool) -> Result<()> {
    if ms == 0 {
        return Ok(());
    }
    let t = ms as f32 / 1000.;
    let (start, dir) = if enter { (0., 1.) } else { (1., -1.) };
    // SAFETY: DWM owns the animation clock. Group retains the animation after commit.
    unsafe {
        let curve = device.CreateAnimation()?;
        curve.AddCubic(
            0.,
            start,
            3. * dir / t,
            -3. * dir / (t * t),
            dir / (t * t * t),
        )?;
        curve.End(t as f64, start + dir)?;
        let effect = device.CreateEffectGroup()?;
        effect.SetOpacity(&curve)?;
        v.SetEffect(&effect)
    }
}
const PAD: f32 = 12.;
impl Layer {
    fn new(
        view: &Composition,
        factory: &IDCompositionSurfaceFactory,
        p: &Panel,
        u: &Ui,
        s: f32,
    ) -> Result<Self> {
        let d = &view.device;
        let b = p.bounds;
        let pad = if p.kind == Kind::Home { 0. } else { PAD };
        let area = b.inset(-pad);
        // SAFETY: surfaces and visuals have a single owning UI device and thread.
        unsafe {
            let group = d.CreateVisual()?;
            if matches!(p.material, Material::Liquid | Material::Frosted) {
                let mut region = rect(Rect::new(b.x * s, b.y * s, b.w * s, b.h * s));
                let sigma = u.a.number(Key::Sigma)
                    * s
                    * if p.material == Material::Liquid {
                        1.15
                    } else {
                        1.
                    };
                region.left += 0.5;
                region.top += 0.5;
                region.right -= 0.5;
                region.bottom -= 0.5;
                let glass = glass::backdrop(
                    d,
                    &view.chain,
                    region,
                    p.radius * s,
                    sigma,
                    if p.material == Material::Liquid {
                        u.a.number(Key::Lens) / 100.
                    } else {
                        0.
                    },
                )?;
                group.AddVisual(&glass, true, None)?;
            }
            if u.playing()
                && !u.policy.no_blur
                && let Some(n) = p
                    .nodes
                    .iter()
                    .find(|n| matches!(n.face, Face::Settings(Widget::Preview)))
            {
                let r = n.rect;
                let frame = glass::preview(d, &view.chain, r, s, u)?;
                group.AddVisual(&frame, false, None)?;
            }
            let surface = factory.CreateSurface(
                (area.w * s).ceil() as u32,
                (area.h * s).ceil() as u32,
                DXGI_FORMAT_B8G8R8A8_UNORM,
                DXGI_ALPHA_MODE_PREMULTIPLIED,
            )?;
            let ink = d.CreateVisual()?;
            ink.SetContent(&surface)?;
            ink.SetOffsetX2(area.x * s)?;
            ink.SetOffsetY2(area.y * s)?;
            group.AddVisual(&ink, false, None)?;
            Ok(Self {
                group,
                surface,
                panel: p.clone(),
                style: u.a.clone(),
                scale: s,
                palette: Palette::new(&u.a, u.policy),
                states: [None; 3],
                preview: (u.playing()
                    && !u.policy.no_blur
                    && u.dashboard()
                    && p.kind == Kind::Popup)
                    .then(|| u.policy.material(&u.a, false)),
                motion: u.policy.duration(&u.a, 100) != 0,
                exit: None,
                feedback: Feedback::default(),
                transition: None,
            })
        }
    }
    fn draw(&self, painter: &mut Option<Painter>, u: &Ui) -> Result<()> {
        let area = self.panel.bounds.inset(if self.panel.kind == Kind::Home {
            0.
        } else {
            -PAD
        });
        // SAFETY: BeginDraw returns an already drawing context. Drop it before
        // exactly one surface EndDraw, including on resource or text failure.
        unsafe {
            let mut offset = POINT::default();
            let dc: ID2D1DeviceContext = self.surface.BeginDraw(None, &mut offset)?;
            let s = self.scale;
            dc.SetDpi(96., 96.);
            dc.SetTransform(&Matrix3x2 {
                M11: s,
                M22: s,
                M31: offset.x as f32 - area.x * s,
                M32: offset.y as f32 - area.y * s,
                ..Default::default()
            });
            let result = (|| {
                if painter.is_none() {
                    *painter = Some(Painter::new(&dc)?)
                }
                if let Some(p) = painter {
                    p.paint(&dc, &self.panel, u, &self.feedback)?
                }
                Ok(())
            })();
            drop(dc);
            let end = self.surface.EndDraw();
            result.and(end)
        }
    }
}
impl Overlay {
    pub fn render(&mut self, view: &Composition, u: &Ui, s: f32) -> Result<Option<u32>> {
        let now = Instant::now();
        let device = &view.device;
        let menu = u.popup.as_ref().map(|popup| popup.menu);
        let page_changed = self.menu.is_some() && menu.is_some() && self.menu != menu;
        self.menu = menu;
        let mut changed = false;
        let mut structure = false;
        let mut next = None;
        let dashboard = u.dashboard();
        let mut remaining = std::mem::take(&mut self.layers);
        for p in &u.frame.panels {
            let old = remaining
                .iter()
                .position(|l| l.panel.kind == p.kind)
                .map(|i| remaining.remove(i));
            let navigate = p.kind == Kind::Popup && page_changed;
            let enter = navigate || old.as_ref().is_none_or(|l| l.exit.is_some());
            let stable = old.filter(|l| {
                l.preview
                    == (u.playing() && !u.policy.no_blur && dashboard && p.kind == Kind::Popup)
                        .then(|| u.policy.material(&u.a, false))
                    && (l.preview.is_none()
                        || (l.style.get(Key::Layout) == u.a.get(Key::Layout)
                            && l.style.get(Key::Radius) == u.a.get(Key::Radius)))
                    && !navigate
                    && l.panel.bounds == p.bounds
                    && l.panel.material == p.material
                    && l.panel.radius == p.radius
                    && s == l.scale
                    && l.style.get(Key::Sigma) == u.a.get(Key::Sigma)
                    && l.style.get(Key::Lens) == u.a.get(Key::Lens)
                    && l.exit.is_none()
            });
            let states = if u.popup.is_some() && p.kind != Kind::Popup {
                [None; 3]
            } else {
                [u.hover, u.focus, u.pressed]
            }
            .map(|a| a.filter(|v| p.nodes.iter().any(|n| n.action == Some(*v))));
            let palette = Palette::new(&u.a, u.policy);
            let mut layer = if let Some(mut l) = stable {
                let motion = u.policy.duration(&u.a, 100) != 0;
                if !motion && l.motion {
                    // SAFETY: stop an in-flight entrance when switching motion off.
                    unsafe { l.group.SetEffect(None)? }
                    changed = true;
                }
                l.motion = motion;
                if l.transition.is_none()
                    && l.panel == *p
                    && l.states == states
                    && l.style == u.a
                    && l.palette == palette
                {
                    self.layers.push(l);
                    continue;
                }
                l
            } else {
                if self.factory.is_none() {
                    self.factory = Some(factory(device)?)
                }
                let l = Layer::new(
                    view,
                    self.factory
                        .as_ref()
                        .ok_or_else(|| Error::from_hresult(E_FAIL))?,
                    p,
                    u,
                    s,
                )?;
                if enter && p.kind != Kind::Home {
                    fade(
                        device,
                        &l.group,
                        u.policy.duration(
                            &u.a,
                            if p.kind == Kind::Tip {
                                85
                            } else if navigate {
                                115
                            } else {
                                185
                            },
                        ),
                        true,
                    )?
                }
                structure = true;
                l
            };
            if layer.states != states {
                let duration = u
                    .policy
                    .duration(&u.a, if states[2].is_some() { 65 } else { 100 });
                layer.feedback.previous = layer.states;
                layer.feedback.current = states;
                // Avoid a burst of full-workspace redraws for one hovered settings row.
                layer.transition = Some((now, if dashboard { 0 } else { duration }));
            }
            if let Some((start, duration)) = layer.transition {
                let ms = if u.policy.duration(&u.a, 100) == 0 {
                    0
                } else {
                    duration
                };
                layer.feedback.amount = ease((now - start).as_secs_f32() * 1000., ms);
                if layer.feedback.amount < 1. {
                    next = Some(12)
                } else {
                    layer.transition = None
                }
            }
            layer.panel = p.clone();
            layer.states = states;
            layer.style = u.a.clone();
            layer.palette = palette;
            layer.draw(&mut self.painter, u)?;
            changed = true;
            self.layers.push(layer)
        }
        for mut l in remaining {
            let ms = u.policy.duration(&u.a, 140);
            if ms > 0
                && matches!(l.panel.kind, Kind::Transport | Kind::Popup | Kind::Tip)
                && (u.playing() || l.panel.kind == Kind::Popup)
                && (!u.policy.no_blur
                    || !matches!(l.panel.material, Material::Liquid | Material::Frosted))
            {
                if l.exit.is_none() {
                    fade(device, &l.group, ms, false)?;
                    l.exit = Some(now + Duration::from_millis(ms as u64));
                    changed = true;
                }
                if let Some(t) = l.exit.filter(|t| *t > now) {
                    let delay = (t - now).as_millis() as u32 + 1;
                    next = Some(next.unwrap_or(delay).min(delay));
                    self.layers.push(l);
                    continue;
                }
            }
            structure = true
        }
        // SAFETY: update the tree atomically. Unchanged panels keep their surfaces.
        unsafe {
            if structure {
                view.root.RemoveAllVisuals()?;
                for layer in &self.layers {
                    view.root.AddVisual(&layer.group, false, None)?
                }
            }
            if changed || structure {
                device.Commit()?
            }
        }
        Ok(next)
    }
}
