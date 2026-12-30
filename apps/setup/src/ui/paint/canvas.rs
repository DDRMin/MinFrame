//! Software Direct2D for Win32 paint DCs. All geometry uses DIPs.
use super::*;
use windows::{
    Win32::Graphics::{
        Direct2D::{Common::*, *},
        DirectWrite::*,
        Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM,
    },
    core::Result,
};

pub(super) struct Palette {
    pub base: u32,
    pub footer: u32,
    pub field: u32,
    pub edge: u32,
    pub ink: u32,
    pub muted: u32,
    pub accent: u32,
    pub on: u32,
    pub link: u32,
    pub glow: u32,
}

pub(super) fn bgr(n: u32) -> COLORREF {
    COLORREF(n.swap_bytes() >> 8)
}

pub(super) fn palette(state: isize) -> Palette {
    if state & CONTRAST != 0 {
        // SAFETY: scalar system color lookup.
        let sys = |v| bgr(unsafe { GetSysColor(v) }).0;
        let base = sys(COLOR_WINDOW);
        let ink = sys(COLOR_WINDOWTEXT);
        Palette {
            base,
            footer: base,
            field: base,
            edge: ink,
            ink,
            muted: ink,
            accent: sys(COLOR_HIGHLIGHT),
            on: sys(COLOR_HIGHLIGHTTEXT),
            link: ink,
            glow: base,
        }
    } else if state & DARK != 0 {
        Palette {
            base: 0x171b22,
            footer: 0x12161c,
            field: 0x252b34,
            edge: 0x39424e,
            ink: 0xf5f8ff,
            muted: 0xb3bfce,
            accent: 0x83cbff,
            on: 0x081d2c,
            link: 0x93d2ff,
            glow: 0x253e58,
        }
    } else {
        Palette {
            base: 0xf8fafd,
            footer: 0xf0f3f7,
            field: 0xffffff,
            edge: 0xc9d1dc,
            ink: 0x111e31,
            muted: 0x4e6076,
            accent: 0x0663ac,
            on: 0xffffff,
            link: 0x065b9f,
            glow: 0xd8edff,
        }
    }
}

fn color(rgb: u32, a: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: (rgb >> 16) as f32 / 255.,
        g: ((rgb >> 8) & 255) as f32 / 255.,
        b: (rgb & 255) as f32 / 255.,
        a,
    }
}
pub(super) fn area(x: f32, y: f32, w: f32, h: f32) -> D2D_RECT_F {
    D2D_RECT_F {
        left: x,
        top: y,
        right: x + w,
        bottom: y + h,
    }
}
fn rounded(rect: D2D_RECT_F, r: f32) -> D2D1_ROUNDED_RECT {
    D2D1_ROUNDED_RECT {
        rect,
        radiusX: r,
        radiusY: r,
    }
}

pub(super) struct Canvas {
    pub prompt: Option<prompt::Content>,
    target: ID2D1DCRenderTarget,
    brush: ID2D1SolidColorBrush,
    fonts: IDWriteFactory,
}

// One owning pointer in the extra bytes reserved by the setup window class.
// Release graphics while the UI thread and its DLLs are still live.
pub(super) fn attach(h: HWND, prompt: Option<prompt::Content>) -> Result<()> {
    let canvas = Box::new(Canvas::new(prompt)?);
    // SAFETY: registered class reserves one aligned pointer slot. The new
    // window is hidden until this slot is initialized and has a single owner.
    unsafe {
        SetWindowLongPtrW(h, WINDOW_LONG_PTR_INDEX(0), Box::into_raw(canvas) as isize);
    }
    Ok(())
}

pub(super) fn detach(h: HWND) {
    // SAFETY: WM_NCDESTROY runs after child teardown. Clear the slot before
    // dropping its sole Box, including when window creation failed early.
    unsafe {
        let ptr = SetWindowLongPtrW(h, WINDOW_LONG_PTR_INDEX(0), 0) as *mut Canvas;
        if !ptr.is_null() {
            drop(Box::from_raw(ptr));
        }
    }
}

pub(super) fn draw(
    h: HWND,
    dc: HDC,
    r: RECT,
    paint: impl FnOnce(&Canvas, Palette, f32, f32) -> Result<()>,
) {
    if r.right <= r.left || r.bottom <= r.top {
        return;
    }
    let render = || -> Result<()> {
        // SAFETY: the borrowed DC stays live through EndDraw. The callback
        // issues only drawing commands and cannot dispatch nested UI messages.
        unsafe {
            // Only the owning setup HWND is passed here. Its extra bytes
            // retain the canvas from attach through WM_NCDESTROY.
            let Some(a) =
                (GetWindowLongPtrW(h, WINDOW_LONG_PTR_INDEX(0)) as *const Canvas).as_ref()
            else {
                return Ok(());
            };
            let dpi = GetDpiForWindow(h) as f32;
            let c = palette(GetWindowLongPtrW(h, GWLP_USERDATA));
            a.target.BindDC(dc, &r)?;
            a.target.SetDpi(dpi, dpi);
            a.target.BeginDraw();
            let result = paint(
                a,
                c,
                (r.right - r.left) as f32 * 96. / dpi,
                (r.bottom - r.top) as f32 * 96. / dpi,
            );
            a.target.EndDraw(None, None)?;
            result
        }
    };
    if render().is_err() {
        // SAFETY: notify the owner thread without unwinding through a Win32 callback.
        unsafe {
            let _ = PostMessageW(Some(h), super::super::DRAW_FAILED, WPARAM(0), LPARAM(0));
        }
    }
}

impl Canvas {
    fn new(prompt: Option<prompt::Content>) -> Result<Self> {
        // SAFETY: the factory and all drawing resources stay on the setup thread.
        unsafe {
            let factory: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let target = factory.CreateDCRenderTarget(&D2D1_RENDER_TARGET_PROPERTIES {
                r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE,
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_IGNORE,
                },
                ..Default::default()
            })?;
            let brush = target.CreateSolidColorBrush(&color(0, 1.), None)?;
            let fonts = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            Ok(Self {
                prompt,
                target,
                brush,
                fonts,
            })
        }
    }

    pub fn clear(&self, rgb: u32) {
        // SAFETY: an active draw borrows the color for this call only.
        unsafe {
            self.target.Clear(Some(&color(rgb, 1.)));
        }
    }
    pub fn panel(&self, r: D2D_RECT_F, radius: f32, rgb: u32) {
        self.tint(r, radius, rgb, 1.);
    }
    pub fn tint(&self, r: D2D_RECT_F, radius: f32, rgb: u32, alpha: f32) {
        // SAFETY: this brush belongs to the bound render target.
        unsafe {
            self.brush.SetColor(&color(rgb, alpha));
            self.target
                .FillRoundedRectangle(&rounded(r, radius), &self.brush);
        }
    }
    pub fn stroke(&self, r: D2D_RECT_F, radius: f32, rgb: u32, width: f32) {
        // SAFETY: geometry and brush remain live during drawing.
        unsafe {
            self.brush.SetColor(&color(rgb, 1.));
            self.target
                .DrawRoundedRectangle(&rounded(r, radius), &self.brush, width, None);
        }
    }
    pub fn text(
        &self,
        value: &str,
        rect: D2D_RECT_F,
        size: f32,
        rgb: u32,
        bold: bool,
        center: bool,
    ) -> Result<()> {
        // SAFETY: DirectWrite copies the family and locale. DrawText consumes
        // the bounded UTF-16 input before returning.
        unsafe {
            let format = self.fonts.CreateTextFormat(
                w!("Segoe UI"),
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
            format.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
            format.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
            if center {
                format.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER)?;
            }
            self.brush.SetColor(&color(rgb, 1.));
            self.target.DrawText(
                &value.encode_utf16().collect::<Vec<_>>(),
                &format,
                &rect,
                &self.brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                DWRITE_MEASURING_MODE_NATURAL,
            );
        }
        Ok(())
    }
    pub fn sky(&self, width: f32, rgb: u32, left: f32, top: f32) -> Result<()> {
        let stops = [
            D2D1_GRADIENT_STOP {
                position: 0.,
                color: color(rgb, 1.),
            },
            D2D1_GRADIENT_STOP {
                position: 1.,
                color: color(rgb, 0.),
            },
        ];
        let mut gradient = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES {
            radiusX: width * 0.84,
            radiusY: 146.,
            ..Default::default()
        };
        gradient.center.X = width - 34. - left;
        gradient.center.Y = -top;
        // SAFETY: the gradient lives in the render target's resource domain.
        unsafe {
            let colors = self.target.CreateGradientStopCollection(
                &stops,
                D2D1_GAMMA_2_2,
                D2D1_EXTEND_MODE_CLAMP,
            )?;
            let brush = self
                .target
                .CreateRadialGradientBrush(&gradient, None, &colors)?;
            self.target
                .FillRectangle(&area(-left, -top, width, 144.), &brush);
        }
        Ok(())
    }
    pub fn wave(&self, x: f32, y: f32, rgb: u32) {
        for (i, height) in [
            5., 10., 18., 12., 23., 36., 26., 15., 22., 45., 31., 17., 10., 18., 12., 6.,
        ]
        .into_iter()
        .enumerate()
        {
            self.tint(
                area(x - 38. + i as f32 * 5., y - height / 2., 2.6, height),
                1.3,
                rgb,
                0.22 + height / 140.,
            );
        }
    }
    fn line(&self, from: (f32, f32), to: (f32, f32), rgb: u32) {
        let point = |(x, y)| windows_numerics::Vector2 { X: x, Y: y };
        // SAFETY: coordinates are values and brush belongs to the target.
        unsafe {
            self.brush.SetColor(&color(rgb, 1.));
            self.target
                .DrawLine(point(from), point(to), &self.brush, 1.6, None);
        }
    }
    pub fn check(&self, x: f32, y: f32, rgb: u32) {
        self.line((x - 4., y), (x - 1., y + 3.), rgb);
        self.line((x - 1.6, y + 3.5), (x + 4.5, y - 3.), rgb);
    }
    pub fn chevron(&self, x: f32, y: f32, rgb: u32, open: bool) {
        let dy = if open { -2. } else { 2. };
        self.line((x - 4., y - dy), (x + 0.5, y + dy), rgb);
        self.line((x - 0.5, y + dy), (x + 4., y - dy), rgb);
    }
}
