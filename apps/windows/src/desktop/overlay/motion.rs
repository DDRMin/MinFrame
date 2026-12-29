//! Elapsed-time glyph motion and compositor-owned panel transitions.
use super::*;

/// Sample on the UI thread only while the two contours are changing.
/// Reversing halfway uses the current silhouette as the next starting point.
pub(super) struct Morph {
    from: f32,
    to: f32,
    start: Instant,
    pub(super) ms: u32,
}
impl Morph {
    pub(super) fn new(stage: Stage, now: Instant) -> Self {
        let to = f32::from(stage == Stage::Playing);
        Self {
            from: to,
            to,
            start: now,
            ms: 0,
        }
    }
    fn value(&self, now: Instant) -> f32 {
        if self.ms == 0 {
            return self.to;
        }
        let t = ((now - self.start).as_secs_f32() * 1000. / self.ms as f32).min(1.);
        if t >= 1. {
            return self.to;
        }
        self.from + (self.to - self.from) * t * t * (3. - 2. * t)
    }
    pub(super) fn update(&mut self, stage: Stage, ms: u32, now: Instant) -> f32 {
        let target = f32::from(stage == Stage::Playing);
        if ms == 0 {
            *self = Self::new(stage, now);
        } else if target != self.to {
            self.from = self.value(now);
            self.to = target;
            self.start = now;
            self.ms = (ms as f32 * (self.to - self.from).abs().sqrt()).round() as u32;
        }
        let t = self.value(now);
        if t == self.to {
            self.ms = 0;
        }
        t
    }
}

#[derive(Clone, Copy)]
enum Path {
    Fade,
    Slide(f32),
    Popup(f32, f32, f32),
}

/// DWM runs the cubic. Retain its endpoints so a quick reversal starts
/// at the interpolated position instead of snapping back to full opacity.
#[derive(Clone, Copy)]
pub(super) struct Reveal {
    start: Instant,
    ms: u32,
    from: f32,
    to: f32,
    path: Path,
}
impl Reveal {
    pub(super) fn new(p: &Panel, u: &Ui, scale: f32) -> Self {
        let path = match (p.kind, &u.popup) {
            (Kind::Transport, _) => Path::Slide(10. * scale),
            (Kind::Popup, Some(pop)) if !u.dashboard() => {
                let b = p.bounds;
                let x = (pop.anchor.x + pop.anchor.w * 0.5).clamp(b.x, b.x + b.w);
                let y = (pop.anchor.y + pop.anchor.h * 0.5).clamp(b.y, b.y + b.h);
                let dy = if y > b.y + b.h * 0.5 { 7. } else { -7. };
                Path::Popup(x * scale, y * scale, dy * scale)
            }
            _ => Path::Fade,
        };
        Self {
            start: Instant::now(),
            ms: 0,
            from: 1.,
            to: 1.,
            path,
        }
    }
    pub(super) fn value(&self, now: Instant) -> f32 {
        let t = now.saturating_duration_since(self.start).as_secs_f32() * 1000.;
        let progress = if self.ms == 0 || t >= self.ms as f32 {
            1.
        } else if self.to == 1. {
            ease(t, self.ms)
        } else {
            let f = t / self.ms as f32;
            f * f * (3. - 2. * f)
        };
        self.from + (self.to - self.from) * progress
    }
    fn curve(
        &self,
        device: &IDCompositionDevice,
        hidden: f32,
        shown: f32,
    ) -> Result<IDCompositionAnimation> {
        let start = hidden + (shown - hidden) * self.from;
        let end = hidden + (shown - hidden) * self.to;
        let t = self.ms as f32 / 1000.;
        let d = end - start;
        let (a, b, c) = if self.to == 1. {
            (3., -3., 1.)
        } else {
            (0., 3., -2.)
        };
        // SAFETY: nonzero duration, scalar coefficients, device owns the playback clock.
        unsafe {
            let curve = device.CreateAnimation()?;
            curve.AddCubic(0., start, a * d / t, b * d / (t * t), c * d / (t * t * t))?;
            curve.End(t as f64, end)?;
            Ok(curve)
        }
    }
    pub(super) fn animate(
        &mut self,
        device: &IDCompositionDevice,
        group: &IDCompositionVisual,
        now: Instant,
        ms: u32,
        from: f32,
        to: f32,
    ) -> Result<()> {
        self.start = now;
        self.ms = ms;
        self.from = from;
        self.to = to;
        // SAFETY: the visual retains effects, transforms and animation curves
        // on the same DComp device. No frame copies or timer-driven transforms.
        unsafe {
            if ms == 0 {
                group.SetEffect(None)?;
                group.SetTransform2(&Matrix3x2 {
                    M11: 1.,
                    M22: 1.,
                    ..Default::default()
                })?;
                group.SetOffsetY2(0.)?;
                return Ok(());
            }
            let effect = device.CreateEffectGroup()?;
            effect.SetOpacity(&self.curve(device, 0., 1.)?)?;
            group.SetEffect(&effect)?;
            if let Path::Popup(x, y, dy) = self.path {
                let transform = device.CreateScaleTransform()?;
                transform.SetCenterX2(x)?;
                transform.SetCenterY2(y)?;
                let growth = self.curve(device, 0.945, 1.)?;
                transform.SetScaleX(&growth)?;
                transform.SetScaleY(&growth)?;
                group.SetTransform(&transform)?;
                group.SetOffsetY(&self.curve(device, dy, 0.)?)?;
            } else if let Path::Slide(dy) = self.path {
                group.SetOffsetY(&self.curve(device, dy, 0.)?)?;
            } else {
                group.SetOffsetY2(0.)?;
            }
        }
        Ok(())
    }
    pub(super) fn limit_motion(&mut self) {
        self.path = Path::Fade;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn popup_reverses_from_current_opacity_and_finishes() {
        let start = Instant::now();
        let mut reveal = Reveal {
            start,
            ms: 200,
            from: 0.,
            to: 1.,
            path: Path::Fade,
        };
        let half = start + Duration::from_millis(100);
        assert_eq!(reveal.value(start), 0.);
        let visible = reveal.value(half);
        assert_eq!(visible, 0.875);
        reveal = Reveal {
            start: half,
            from: visible,
            to: 0.,
            ..reveal
        };
        assert_eq!(reveal.value(half), visible);
        assert_eq!(
            reveal.value(half + Duration::from_millis(100)),
            visible * 0.5
        );
        assert_eq!(reveal.value(half + Duration::from_millis(200)), 0.);
        reveal.ms = 0;
        assert_eq!(reveal.value(half), 0.);
    }

    #[test]
    fn morph_reverses_without_jumping_and_stops() {
        let start = Instant::now();
        let mut morph = Morph::new(Stage::Paused, start);
        let half = start + Duration::from_millis(120);
        assert_eq!(morph.update(Stage::Playing, 240, start), 0.);
        assert_eq!(morph.update(Stage::Playing, 240, half), 0.5);
        assert_eq!(morph.update(Stage::Paused, 240, half), 0.5);
        assert_eq!(
            morph.update(Stage::Paused, 240, half + Duration::from_millis(200)),
            0.
        );
        assert_eq!(morph.ms, 0);
        assert_eq!(
            morph.update(Stage::Playing, 0, half + Duration::from_millis(225)),
            1.
        );
        assert_eq!(morph.ms, 0);
    }
}
