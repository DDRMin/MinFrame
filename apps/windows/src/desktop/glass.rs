//! Sample the already composed video in client pixels. No back buffer access.
use windows::{
    Win32::Graphics::{Direct2D::Common::D2D_RECT_F, DirectComposition::*, Dxgi::IDXGISwapChain1},
    core::{Interface, Result},
};

pub(super) fn backdrop(
    device: &IDCompositionDevice,
    chain: &IDXGISwapChain1,
    area: D2D_RECT_F,
    radius: f32,
    sigma: f32,
    lens: f32,
) -> Result<IDCompositionVisual> {
    // SAFETY: all objects belong to this session. The source borrows no pixels,
    // SetContent retains a COM reference until the subtree is detached.
    unsafe {
        let layer = device.CreateVisual()?;
        let filter = device.CreateVisual()?;
        let source = device.CreateVisual()?;
        source.SetContent(chain)?;
        // A narrow magnified copy under the normal center bends the rim.
        // The outer rounded mask confines both views to the same panel.
        if lens > 0. {
            let k = 1. + lens;
            source.SetTransform2(&windows_numerics::Matrix3x2 {
                M11: k,
                M22: k,
                M31: -lens * (area.left + area.right) / 2.,
                M32: -lens * (area.top + area.bottom) / 2.,
                ..Default::default()
            })?;
        }
        let margin = 3. * sigma;
        source.SetClip2(&D2D_RECT_F {
            left: area.left - margin,
            top: area.top - margin,
            right: area.right + margin,
            bottom: area.bottom + margin,
        })?;
        let blur = device
            .cast::<IDCompositionDevice3>()?
            .CreateGaussianBlurEffect()?;
        blur.SetStandardDeviation2(sigma)?;
        filter.AddVisual(&source, true, None)?;
        filter.SetEffect(&blur)?;
        let mask = device.CreateRectangleClip()?;
        mask.SetLeft2(area.left)?;
        mask.SetTop2(area.top)?;
        mask.SetRight2(area.right)?;
        mask.SetBottom2(area.bottom)?;
        mask.SetTopLeftRadiusX2(radius)?;
        mask.SetTopLeftRadiusY2(radius)?;
        mask.SetTopRightRadiusX2(radius)?;
        mask.SetTopRightRadiusY2(radius)?;
        mask.SetBottomLeftRadiusX2(radius)?;
        mask.SetBottomLeftRadiusY2(radius)?;
        mask.SetBottomRightRadiusX2(radius)?;
        mask.SetBottomRightRadiusY2(radius)?;
        layer.AddVisual(&filter, true, None)?;
        if lens > 0. {
            let edge = (area.bottom - area.top).min(area.right - area.left) * 0.035;
            let inset = D2D_RECT_F {
                left: area.left + edge,
                top: area.top + edge,
                right: area.right - edge,
                bottom: area.bottom - edge,
            };
            let center = backdrop(device, chain, inset, (radius - edge).max(0.), sigma, 0.)?;
            layer.AddVisual(&center, false, None)?;
        }
        layer.SetClip(&mask)?;
        Ok(layer)
    }
}

/// Scale the already presented SDR plane into the preview opening on the settings page.
pub(super) fn preview(
    d: &IDCompositionDevice,
    chain: &IDXGISwapChain1,
    r: player_core::ui::Rect,
    s: f32,
    u: &player_core::ui::Ui,
) -> Result<IDCompositionVisual> {
    use player_core::ui::{Key, Material, preview_bar};
    // SAFETY: all content belongs to the current composition session.
    // Transform the clip back into video coordinates for regional filtering.
    unsafe {
        let desc = chain.GetDesc1()?;
        let w = desc.Width.max(1) as f32;
        let h = desc.Height.max(1) as f32;
        let zoom = (r.w * s / w).max(r.h * s / h);
        let transform = windows_numerics::Matrix3x2 {
            M11: zoom,
            M22: zoom,
            M31: (r.x + r.w / 2.) * s - w * zoom / 2.,
            M32: (r.y + r.h / 2.) * s - h * zoom / 2.,
            ..Default::default()
        };
        let visual = d.CreateVisual()?;
        let video = d.CreateVisual()?;
        video.SetContent(chain)?;
        video.SetTransform2(&transform)?;
        visual.AddVisual(&video, true, None)?;
        let material = u.policy.material(&u.a, false);
        if matches!(material, Material::Liquid | Material::Frosted) {
            let (bar, rad) = preview_bar(r, &u.a);
            let region = D2D_RECT_F {
                left: (bar.x * s - transform.M31) / zoom,
                top: (bar.y * s - transform.M32) / zoom,
                right: ((bar.x + bar.w) * s - transform.M31) / zoom,
                bottom: ((bar.y + bar.h) * s - transform.M32) / zoom,
            };
            let lens = if material == Material::Liquid {
                u.a.number(Key::Lens) / 100.
            } else {
                0.
            };
            let blurred = backdrop(
                d,
                chain,
                region,
                rad * s / zoom,
                (u.a.number(Key::Sigma) * s * 0.5 / zoom).min(64.),
                lens,
            )?;
            blurred.SetTransform2(&transform)?;
            visual.AddVisual(&blurred, false, None)?;
        }
        let clip = d.CreateRectangleClip()?;
        clip.SetLeft2(r.x * s)?;
        clip.SetTop2(r.y * s)?;
        clip.SetRight2((r.x + r.w) * s)?;
        clip.SetBottom2((r.y + r.h) * s)?;
        let radius = 9. * s;
        clip.SetTopLeftRadiusX2(radius)?;
        clip.SetTopLeftRadiusY2(radius)?;
        clip.SetTopRightRadiusX2(radius)?;
        clip.SetTopRightRadiusY2(radius)?;
        clip.SetBottomLeftRadiusX2(radius)?;
        clip.SetBottomLeftRadiusY2(radius)?;
        clip.SetBottomRightRadiusX2(radius)?;
        clip.SetBottomRightRadiusY2(radius)?;
        visual.SetClip(&clip)?;
        Ok(visual)
    }
}
