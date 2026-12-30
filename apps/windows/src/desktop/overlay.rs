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

// Hover, keyboard focus, press and the button owning the open popup.
type States = [Option<Action>; 4];

fn interactions(p: &Panel, u: &Ui) -> States {
    if let Some(pop) = &u.popup
        && p.kind != Kind::Popup
    {
        let trigger = p
            .nodes
            .iter()
            .filter_map(|n| n.action)
            .find(|action| action.menu() == Some(pop.menu));
        return [None, None, None, trigger];
    }
    // The start surface has keyboard focus feedback only. Avoid repainting
    // the window on pointer entry and during the modal picker.
    let pointer = |a: &Action| !(u.stage == Stage::Idle && *a == Action::Open);
    [
        u.hover.filter(pointer).filter(|_| u.a.on(Key::Hover)),
        u.focus,
        u.pressed.filter(pointer),
        None,
    ]
    .map(|a| a.filter(|v| p.nodes.iter().any(|n| n.action == Some(*v))))
}

/// Interpolate just the current interaction. No ticks after the trailing edge.
#[derive(Default)]
pub struct Feedback {
    previous: States,
    current: States,
    amount: f32,
    pub pause: f32,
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
mod motion;
mod ripple;
use motion::{Morph, Reveal};
use ripple::Ripple;

struct Layer {
    group: IDCompositionVisual,
    surface: IDCompositionSurface,
    panel: Panel,
    scale: f32,
    style: Appearance,
    palette: Palette,
    states: States,
    motion: bool,
    ripple: Option<Ripple>,
    reveal: Reveal,
    preview: Option<Material>,
    exit: Option<Instant>,
    feedback: Feedback,
    play: Morph,
    transition: Option<(Instant, u32)>,
}
#[derive(Default)]
pub struct Overlay {
    factory: Option<IDCompositionSurfaceFactory>,
    painter: Option<Painter>,
    layers: Vec<Layer>,
    viewport: ((u32, u32), f32, bool),
    menu: Option<Menu>,
    outgoing: Option<Layer>,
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
            let ripple = Ripple::for_panel(p, u);
            if let Some(wave) = ripple {
                match wave.visual(d, factory, s) {
                    Ok(visual) => group.AddVisual(&visual, false, None)?,
                    Err(e) => eprintln!("event=ripple_fallback error={e:?}"),
                }
            }
            Ok(Self {
                group,
                ripple,
                surface,
                panel: p.clone(),
                style: u.a.clone(),
                scale: s,
                palette: Palette::new(&u.a, u.policy),
                states: States::default(),
                preview: (u.playing()
                    && !u.policy.no_blur
                    && u.dashboard()
                    && p.kind == Kind::Popup)
                    .then(|| u.policy.material(&u.a, false)),
                reveal: Reveal::new(p, u, s),
                motion: u.policy.duration(&u.a, 100) != 0,
                exit: None,
                feedback: Feedback::default(),
                play: Morph::new(u.stage, Instant::now()),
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
    /// The input model drops the bar immediately. Dialogue must clear the retained
    /// visual until the compositor exit has finished and we detach it.
    pub fn transport_exiting(&self) -> bool {
        self.layers
            .iter()
            .any(|l| l.panel.kind == Kind::Transport && l.exit.is_some())
    }

    pub fn render(
        &mut self,
        view: &Composition,
        u: &Ui,
        size: (u32, u32),
        s: f32,
    ) -> Result<Option<u32>> {
        let now = Instant::now();
        let viewport = (size, s, u.fullscreen);
        let same_viewport = self.viewport == viewport;
        self.viewport = viewport;
        let device = &view.device;
        let menu = u.popup.as_ref().map(|popup| popup.menu);
        let page_changed = self.menu.is_some() && menu.is_some() && self.menu != menu;
        self.menu = menu;
        let mut changed = false;
        let mut structure = false;
        let mut next = None;
        let dashboard = u.dashboard();
        let reduced = u.policy.battery || u.a.get(Key::Motion) == 2;
        if self.outgoing.is_some()
            && (menu.is_none()
                || u.policy.duration(&u.a, 100) == 0
                || self.outgoing.as_ref().is_some_and(|page| {
                    page.scale != s
                        || page.exit.is_none_or(|end| end <= now)
                        || u.policy.no_blur
                            && matches!(page.panel.material, Material::Frosted | Material::Liquid)
                }))
        {
            self.outgoing = None;
            structure = true;
        }
        let mut remaining = std::mem::take(&mut self.layers);
        for p in &u.frame.panels {
            let mut old = remaining
                .iter()
                .position(|l| l.panel.kind == p.kind)
                .map(|i| remaining.remove(i));
            let navigate = p.kind == Kind::Popup && page_changed;
            let enter = navigate || old.as_ref().is_none_or(|l| l.exit.is_some());
            let from = old
                .as_ref()
                .filter(|l| l.exit.is_some() && !navigate)
                .map_or(0., |l| l.reveal.value(now));
            if navigate {
                // Keep at most one outgoing page. It no longer accepts input.
                self.outgoing = None;
                let ms = u.policy.duration(&u.a, 125);
                if ms > 0
                    && let Some(mut page) = old.take()
                    && page.scale == s
                    && (!u.policy.no_blur
                        || !matches!(page.panel.material, Material::Liquid | Material::Frosted))
                {
                    let visible = page.reveal.value(now);
                    if reduced {
                        page.reveal.limit_motion();
                    }
                    page.reveal
                        .animate(device, &page.group, now, ms, visible, 0.)?;
                    page.exit = Some(now + Duration::from_millis(ms.into()));
                    self.outgoing = Some(page);
                }
            }
            let stable = old.filter(|l| {
                l.preview
                    == (u.playing() && !u.policy.no_blur && dashboard && p.kind == Kind::Popup)
                        .then(|| u.policy.material(&u.a, false))
                    && (l.preview.is_none()
                        || (l.style.get(Key::Layout) == u.a.get(Key::Layout)
                            && l.style.get(Key::Radius) == u.a.get(Key::Radius)))
                    && !navigate
                    && l.ripple == Ripple::for_panel(p, u)
                    && l.panel.bounds == p.bounds
                    && l.panel.material == p.material
                    && l.panel.radius == p.radius
                    && s == l.scale
                    && l.style.get(Key::Sigma) == u.a.get(Key::Sigma)
                    && l.style.get(Key::Lens) == u.a.get(Key::Lens)
                    && (l.exit.is_none() || p.kind == Kind::Transport && same_viewport)
            });
            let states = interactions(p, u);
            let palette = Palette::new(&u.a, u.policy);
            let mut layer = if let Some(mut l) = stable {
                let motion = u.policy.duration(&u.a, 100) != 0;
                if l.exit.take().is_some() {
                    // Reverse in place, retaining the blur, ink and play/pause morph.
                    l.reveal = Reveal::new(p, u, s);
                    if reduced {
                        l.reveal.limit_motion();
                    }
                    let ms = u.policy.duration(&u.a, 185);
                    l.reveal.animate(device, &l.group, now, ms, from, 1.)?;
                    changed = true;
                } else if !motion && l.motion {
                    l.reveal.animate(device, &l.group, now, 0, 1., 1.)?;
                    changed = true;
                }
                l.motion = motion;
                if l.transition.is_none()
                    && l.play.ms == 0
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
                let mut l = Layer::new(
                    view,
                    self.factory
                        .as_ref()
                        .ok_or_else(|| Error::from_hresult(E_FAIL))?,
                    p,
                    u,
                    s,
                )?;
                if enter && p.kind != Kind::Home {
                    let base = match p.kind {
                        Kind::Tip => 85,
                        Kind::Popup if navigate => 175,
                        Kind::Popup => 230,
                        _ => 185,
                    };
                    let ms = u.policy.duration(&u.a, base);
                    if reduced {
                        l.reveal.limit_motion();
                    }
                    l.reveal.animate(device, &l.group, now, ms, from, 1.)?;
                }
                structure = true;
                l
            };
            if p.kind == Kind::Transport
                && p.nodes
                    .iter()
                    .any(|n| n.action == Some(Button::Play.into()))
            {
                layer.feedback.pause =
                    layer
                        .play
                        .update(u.stage, u.policy.duration(&u.a, 240), now);
                if layer.play.ms > 0 {
                    next = Some(12);
                }
            }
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
            let transport = l.panel.kind == Kind::Transport;
            let ms = u.policy.duration(&u.a, if transport { 180 } else { 140 });
            if ms > 0
                && (same_viewport || l.panel.kind == Kind::Popup)
                && !(dashboard && transport)
                && matches!(l.panel.kind, Kind::Transport | Kind::Popup | Kind::Tip)
                && (u.playing() || l.panel.kind == Kind::Popup)
                && (!u.policy.no_blur
                    || !matches!(l.panel.material, Material::Liquid | Material::Frosted))
            {
                if l.exit.is_none() {
                    let visible = l.reveal.value(now);
                    if reduced {
                        l.reveal.limit_motion();
                    }
                    l.reveal.animate(device, &l.group, now, ms, visible, 0.)?;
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
        if let Some(end) = self.outgoing.as_ref().and_then(|l| l.exit) {
            let delay = end.saturating_duration_since(now).as_millis() as u32 + 1;
            next = Some(next.unwrap_or(delay).min(delay));
        }
        // SAFETY: update the tree atomically. Unchanged panels keep their surfaces.
        unsafe {
            if structure {
                view.root.RemoveAllVisuals()?;
                for layer in &self.layers {
                    if layer.panel.kind == Kind::Popup
                        && let Some(old) = &self.outgoing
                    {
                        view.root.AddVisual(&old.group, false, None)?;
                    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paused_transport_highlights_the_open_picker_independently_of_hover() {
        let mut ui = Ui::new(Appearance::default(), Policy::default());
        ui.stage = Stage::Paused;
        ui.a.set(Key::Layout, 4);
        ui.layout(1000., 500.);
        let panel = ui
            .frame
            .panels
            .iter()
            .find(|p| p.kind == Kind::Transport)
            .expect("wide transport")
            .clone();
        let audio = Some(Button::Audio.into());
        let subtitles = Some(Button::Subtitles.into());
        ui.hover = audio;
        assert_eq!(interactions(&panel, &ui), [audio, None, None, None]);
        ui.a.set(Key::Hover, 0);
        ui.pressed = audio;
        assert_eq!(interactions(&panel, &ui), [None, None, audio, None]);
        ui.pressed = None;
        ui.open(Menu::Audio, Rect::default(), false);
        assert_eq!(interactions(&panel, &ui), [None, None, None, audio]);
        ui.open(Menu::Subtitles, Rect::default(), true);
        assert_eq!(interactions(&panel, &ui), [None, None, None, subtitles]);
        ui.dismiss();
        assert_eq!(interactions(&panel, &ui), [None; 4]);
    }
}
