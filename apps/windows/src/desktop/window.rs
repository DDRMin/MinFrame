use super::Result;
use player_core::ui::{CAPTION_BUTTON, CAPTION_HEIGHT};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::{
            Direct3D11::ID3D11Device,
            DirectComposition::*,
            Dwm::*,
            Dxgi::{Common::*, IDXGISwapChain1, IDXGISwapChain3},
            Gdi::*,
        },
        System::{Com::*, LibraryLoader::GetModuleHandleW},
        UI::{HiDpi::*, WindowsAndMessaging::*},
    },
    core::{Error, IUnknown, Interface, PCWSTR, w},
};

// MAKEINTRESOURCEW for the icon groups in minframe.rc.
pub(super) const APP_ICON: u16 = 1;
pub(super) const PLAY_ICON: u16 = 2;
pub(super) const PAUSE_ICON: u16 = 3;
fn resource_id(id: u16) -> PCWSTR {
    PCWSTR(std::ptr::without_provenance(usize::from(id)))
}
pub(super) const MEDIA: u32 = WM_APP + 6;
pub(super) const LOST: u32 = WM_APP + 7;
pub(super) const TASKBAR: u32 = WM_APP + 5;
const TASKBAR_MESSAGE: WINDOW_LONG_PTR_INDEX = WINDOW_LONG_PTR_INDEX(size_of::<isize>() as i32);
pub(super) const CANCEL: u32 = WM_APP + 4;
pub(super) const WAKE: u32 = WM_APP + 1;
pub(super) const RESIZE: u32 = WM_APP + 2;
pub(super) const DISPLAY: u32 = WM_APP + 3;
pub(super) const SAMPLE: usize = 1;
pub(super) const FINISH: usize = 2;

pub(super) struct Icon(pub HICON);
impl Icon {
    pub fn load(resource: u16, size: i32) -> windows::core::Result<Self> {
        // SAFETY: numeric resource in this module. Omitting LR_SHARED gives
        // us ownership of an independent icon of the requested dimensions.
        unsafe {
            let module = HINSTANCE(GetModuleHandleW(None)?.0);
            let image = LoadImageW(
                Some(module),
                resource_id(resource),
                IMAGE_ICON,
                size,
                size,
                LR_DEFAULTCOLOR,
            )?;
            Ok(Self(HICON(image.0)))
        }
    }
}
impl Drop for Icon {
    fn drop(&mut self) {
        // SAFETY: private icon, after replacement or destruction of the HWND.
        unsafe {
            let _ = DestroyIcon(self.0);
        }
    }
}
struct Apartment;
impl Drop for Apartment {
    fn drop(&mut self) {
        // SAFETY: paired successful initialization on this thread.
        unsafe { CoUninitialize() }
    }
}

pub(super) struct Window {
    pub hwnd: HWND,
    pub access: Box<super::access::Access>,
    remember: bool,
    icons: Option<(u32, Icon, Icon)>,
    _com: Apartment,
}
impl Window {
    pub fn new(remember: bool) -> Result<Self> {
        // SAFETY: single startup on the UI thread. Strings and procedure are
        // static, the background brush is stock, no userdata pointers escape.
        unsafe {
            SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2)?;
            CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
            let com = Apartment;
            let instance = HINSTANCE(GetModuleHandleW(None)?.0);
            let class = WNDCLASSW {
                cbWndExtra: 2 * size_of::<isize>() as i32,
                style: CS_DBLCLKS,
                hInstance: instance,
                lpszClassName: w!("MinFrame.Window"),
                lpfnWndProc: Some(procedure),
                // Shared class icon owned by Windows for the life of the module.
                hIcon: LoadIconW(Some(instance), resource_id(APP_ICON))?,
                hCursor: LoadCursorW(None, IDC_ARROW)?,
                hbrBackground: HBRUSH(GetStockObject(BLACK_BRUSH).0),
                ..Default::default()
            };
            if RegisterClassW(&class) == 0 {
                return Err(Error::from_thread().into());
            }
            let hwnd = CreateWindowExW(
                WINDOW_EX_STYLE::default(),
                class.lpszClassName,
                w!("MinFrame"),
                WS_OVERLAPPEDWINDOW,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                1120,
                680,
                None,
                None,
                Some(instance),
                None,
            )?;
            windows::Win32::UI::Shell::DragAcceptFiles(hwnd, true);
            let message = RegisterWindowMessageW(w!("TaskbarButtonCreated"));
            SetWindowLongPtrW(hwnd, TASKBAR_MESSAGE, message as isize);
            if remember && let Some([x, y, w, h]) = super::shell::placement() {
                let mut info = MONITORINFO {
                    cbSize: size_of::<MONITORINFO>() as u32,
                    ..Default::default()
                };
                let monitor = MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST);
                if GetMonitorInfoW(monitor, &mut info).as_bool() {
                    let area = info.rcWork;
                    let width = w.min(area.right - area.left);
                    let height = h.min(area.bottom - area.top);
                    let _ = SetWindowPos(
                        hwnd,
                        None,
                        x.clamp(area.left, area.right - width),
                        y.clamp(area.top, area.bottom - height),
                        width,
                        height,
                        SWP_NOZORDER | SWP_NOACTIVATE,
                    );
                }
            }
            let access = Box::<super::access::Access>::default();
            access.connect(hwnd);
            SetWindowLongPtrW(
                hwnd,
                WINDOW_LONG_PTR_INDEX(0),
                std::ptr::from_ref(access.as_ref()) as isize,
            );
            let mut window = Self {
                hwnd,
                access,
                remember,
                icons: None,
                _com: com,
            };
            window.refresh_icons();
            Ok(window)
        }
    }
    pub fn refresh_icons(&mut self) {
        // SAFETY: owned HWND. WM_SETICON borrows both icons until replaced.
        // Only release the previous pair after both synchronous sends return.
        unsafe {
            let dpi = GetDpiForWindow(self.hwnd);
            if self.icons.as_ref().is_some_and(|icons| icons.0 == dpi) {
                return;
            }
            let large = Icon::load(APP_ICON, GetSystemMetricsForDpi(SM_CXICON, dpi));
            let small = Icon::load(APP_ICON, GetSystemMetricsForDpi(SM_CXSMICON, dpi));
            if let (Ok(big), Ok(small)) = (large, small) {
                for (kind, icon) in [(ICON_BIG, &big), (ICON_SMALL, &small)] {
                    SendMessageW(
                        self.hwnd,
                        WM_SETICON,
                        Some(WPARAM(kind as usize)),
                        Some(LPARAM(icon.0.0 as isize)),
                    );
                }
                self.icons = Some((dpi, big, small));
            }
        }
    }
    pub fn chrome(&self, u: &player_core::ui::Ui, scale: f32, moving: bool) -> Result<()> {
        use player_core::ui::*;
        let custom = u.a.on(Key::Chrome) && !u.fullscreen;
        let title = u.frame.panels.iter().any(|p| p.kind == Kind::Title)
            && (u.popup.is_none() || u.dashboard());
        let hide = u.playing() && !moving && !u.controls() && u.a.on(Key::Cursor);
        // Store scalar hit-test flags only. No UI references escape across nested dispatch.
        let dark = Palette::new(&u.a, u.policy).bg < 0x808080;
        let flags = (custom as isize)
            | ((title as isize) << 1)
            | ((hide as isize) << 2)
            | ((dark as isize) << 3)
            | (((scale * 1000.).round() as isize) << 4);
        // SAFETY: the window class is ours, GWLP_USERDATA holds only these scalar bits.
        unsafe {
            let old = GetWindowLongPtrW(self.hwnd, GWLP_USERDATA);
            if old != flags {
                SetWindowLongPtrW(self.hwnd, GWLP_USERDATA, flags);
                if (old ^ flags) & 8 != 0 {
                    let value = i32::from(dark);
                    let _ = DwmSetWindowAttribute(
                        self.hwnd,
                        DWMWA_USE_IMMERSIVE_DARK_MODE,
                        std::ptr::from_ref(&value).cast(),
                        4,
                    );
                }
                if (old ^ flags) & 1 != 0 {
                    SetWindowPos(
                        self.hwnd,
                        None,
                        0,
                        0,
                        0,
                        0,
                        SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_FRAMECHANGED | SWP_NOACTIVATE,
                    )?
                }
                if (old ^ flags) & 4 != 0 {
                    let mut pt = POINT::default();
                    if GetCursorPos(&mut pt).is_ok() && WindowFromPoint(pt) == self.hwnd {
                        SetCursor(if hide {
                            None
                        } else {
                            Some(LoadCursorW(None, IDC_ARROW)?)
                        });
                    }
                }
            }
        }
        Ok(())
    }
    pub fn size(&self) -> Result<(u32, u32)> {
        let mut rect = RECT::default();
        // SAFETY: owned window and writable RECT.
        unsafe {
            GetClientRect(self.hwnd, &mut rect)?;
        }
        Ok((rect.right as u32, rect.bottom as u32))
    }
    pub fn show(&self) {
        // SAFETY: live HWND on the UI thread.
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_SHOW);
        }
    }
    pub fn timer(&self, id: usize, ms: u32) -> Result<()> {
        // SAFETY: owned HWND, message timer with no callback. Windows removes
        // window timers when the window is destroyed.
        if unsafe { SetTimer(Some(self.hwnd), id, ms, None) } == 0 {
            return Err(Error::from_thread().into());
        }
        Ok(())
    }
    pub fn resize_test(&self) -> Result<()> {
        // SAFETY: only resize the owned window.
        unsafe {
            SetWindowPos(self.hwnd, None, 0, 0, 900, 560, SWP_NOMOVE | SWP_NOZORDER)?;
        }
        Ok(())
    }
    pub fn toggle(&self, saved: &mut Option<WINDOWPLACEMENT>) -> Result<()> {
        let h = self.hwnd;
        let flags = SWP_FRAMECHANGED | SWP_NOZORDER | SWP_NOOWNERZORDER;
        // SAFETY: all handles belong to this window or its nearest monitor.
        // Placement structs are fully sized and live for synchronous calls.
        unsafe {
            let style = GetWindowLongPtrW(h, GWL_STYLE);
            if let Some(placement) = saved.take() {
                SetWindowLongPtrW(h, GWL_STYLE, style | WS_OVERLAPPEDWINDOW.0 as isize);
                SetWindowPlacement(h, &placement)?;
                SetWindowPos(h, None, 0, 0, 0, 0, flags | SWP_NOMOVE | SWP_NOSIZE)?;
            } else {
                let mut placement = WINDOWPLACEMENT {
                    length: size_of::<WINDOWPLACEMENT>() as u32,
                    ..Default::default()
                };
                GetWindowPlacement(h, &mut placement)?;
                let mut info = MONITORINFO {
                    cbSize: size_of::<MONITORINFO>() as u32,
                    ..Default::default()
                };
                GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut info).ok()?;
                let r = info.rcMonitor;
                SetWindowLongPtrW(h, GWL_STYLE, style & !(WS_OVERLAPPEDWINDOW.0 as isize));
                SetWindowPos(
                    h,
                    None,
                    r.left,
                    r.top,
                    r.right - r.left,
                    r.bottom - r.top,
                    flags,
                )?;
                *saved = Some(placement);
            }
        }
        Ok(())
    }
}
impl Drop for Window {
    fn drop(&mut self) {
        // SAFETY: last owner after composition and callback shutdown.
        unsafe {
            SetWindowLongPtrW(self.hwnd, WINDOW_LONG_PTR_INDEX(0), 0);
            self.access.disconnect(self.hwnd);
            if self.remember
                && !IsZoomed(self.hwnd).as_bool()
                && !IsIconic(self.hwnd).as_bool()
                && GetWindowLongPtrW(self.hwnd, GWL_STYLE) & WS_THICKFRAME.0 as isize != 0
            {
                let mut r = RECT::default();
                if GetWindowRect(self.hwnd, &mut r).is_ok()
                    && let Err(e) = super::shell::store_placement(r)
                {
                    eprintln!("event=placement_error error={e:?}")
                }
            }
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

unsafe extern "system" fn procedure(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    // SAFETY: Windows supplies the HWND and message parameters. The DPI RECT
    // is borrowed only during WM_DPICHANGED, never queued as a pointer.
    unsafe {
        let flags = GetWindowLongPtrW(h, GWLP_USERDATA);
        match msg {
            id if id >= 0xc000 && id == GetWindowLongPtrW(h, TASKBAR_MESSAGE) as u32 => {
                // Explorer can send this synchronously on initial creation or restart.
                let _ = PostMessageW(Some(h), TASKBAR, WPARAM(0), LPARAM(0));
            }
            WM_GETOBJECT if l.0 as i32 == windows::Win32::UI::Accessibility::UiaRootObjectId => {
                // Window owns the stable box from registration until Drop clears this slot.
                // Clone the shared snapshot before potentially reentrant UIA dispatch.
                let ptr =
                    GetWindowLongPtrW(h, WINDOW_LONG_PTR_INDEX(0)) as *const super::access::Access;
                if let Some(tree) = ptr.as_ref() {
                    return tree.clone().object(h, w, l);
                }
                return DefWindowProcW(h, msg, w, l);
            }
            WM_KILLFOCUS | WM_ACTIVATEAPP if msg == WM_KILLFOCUS || w.0 == 0 => {
                let _ = PostMessageW(Some(h), LOST, WPARAM(0), LPARAM(0));
                return DefWindowProcW(h, msg, w, l);
            }
            WM_APPCOMMAND if (11..=14).contains(&((l.0 >> 16) & 0xfff)) => {
                let _ = PostMessageW(
                    Some(h),
                    MEDIA,
                    WPARAM(((l.0 >> 16) & 0xfff) as usize),
                    LPARAM(0),
                );
                return LRESULT(1);
            }
            WM_CAPTURECHANGED | WM_CANCELMODE => {
                let _ = PostMessageW(Some(h), CANCEL, WPARAM(0), LPARAM(0));
            }
            WM_SETCURSOR if flags & 4 != 0 && l.0 as u16 == HTCLIENT as u16 => {
                SetCursor(None);
                return LRESULT(1);
            }
            WM_NCCALCSIZE if flags & 1 != 0 && w.0 != 0 => {
                // Let Windows calculate native resize borders, extending the client over the caption.
                let params = l.0 as *mut NCCALCSIZE_PARAMS;
                let top = (*params).rgrc[0].top;
                DefWindowProcW(h, msg, w, l);
                (*params).rgrc[0].top = top
                    + if IsZoomed(h).as_bool() {
                        GetSystemMetricsForDpi(SM_CYSIZEFRAME, GetDpiForWindow(h))
                            + GetSystemMetricsForDpi(SM_CXPADDEDBORDER, GetDpiForWindow(h))
                    } else {
                        0
                    };
            }
            WM_NCHITTEST if flags & 1 != 0 => {
                let default = DefWindowProcW(h, msg, w, l);
                if default.0 != HTCLIENT as isize {
                    return default;
                }
                let mut pt = POINT {
                    x: l.0 as i16 as i32,
                    y: (l.0 >> 16) as i16 as i32,
                };
                let mut r = RECT::default();
                let _ = ScreenToClient(h, &mut pt);
                let _ = GetClientRect(h, &mut r);
                let s = (flags >> 4) as f32 / 1000.;
                if (pt.y as f32) < 4. * s && !IsZoomed(h).as_bool() {
                    return LRESULT(HTTOP as isize);
                }
                if flags & 2 != 0 && (pt.y as f32) < CAPTION_HEIGHT * s {
                    let right = (r.right - pt.x) as f32 / s;
                    if right > CAPTION_BUTTON * 3. {
                        return LRESULT(HTCAPTION as isize);
                    }
                    if right > CAPTION_BUTTON && right <= CAPTION_BUTTON * 2. {
                        return LRESULT(HTMAXBUTTON as isize);
                    }
                }
                return default;
            }
            crate::handoff::PROBE => return LRESULT(crate::handoff::READY as isize),
            WM_CLOSE | WM_DESTROY => PostQuitMessage(0),
            // A change of SDR white in Settings need not broadcast WM_SETTINGCHANGE.
            // Recheck when returning to the player without polling the display.
            WM_ACTIVATEAPP if w.0 != 0 => {
                let _ = PostMessageW(Some(h), DISPLAY, WPARAM(1), LPARAM(0));
                return DefWindowProcW(h, msg, w, l);
            }
            WM_DISPLAYCHANGE | WM_SETTINGCHANGE | WM_MOVE => {
                let _ = PostMessageW(
                    Some(h),
                    DISPLAY,
                    WPARAM(usize::from(msg != WM_MOVE)),
                    LPARAM(0),
                );
            }
            WM_SIZE | WM_EXITSIZEMOVE | WM_EXITMENULOOP => {
                let _ = PostMessageW(Some(h), RESIZE, WPARAM(0), LPARAM(0));
                // A nested Win32 move/menu loop can consume a posted wake
                // before our dispatcher sees it. Drain again on return.
                if matches!(msg, WM_EXITSIZEMOVE | WM_EXITMENULOOP) {
                    let _ = PostMessageW(Some(h), DISPLAY, WPARAM(0), LPARAM(0));
                    let _ = PostMessageW(Some(h), WAKE, WPARAM(0), LPARAM(0));
                }
            }
            WM_DPICHANGED => {
                let r = *(l.0 as *const RECT);
                let _ = SetWindowPos(
                    h,
                    None,
                    r.left,
                    r.top,
                    r.right - r.left,
                    r.bottom - r.top,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
                let _ = PostMessageW(Some(h), RESIZE, WPARAM(0), LPARAM(0));
            }
            _ => return DefWindowProcW(h, msg, w, l),
        }
        LRESULT(0)
    }
}

pub(super) struct Composition {
    target: IDCompositionTarget,
    pub(super) chain: IDXGISwapChain1,
    pub(super) root: IDCompositionVisual,
    gpu: ID3D11Device,
    pub(super) device: IDCompositionDevice,
}
impl Composition {
    pub fn attach(window: &Window, content: &IUnknown) -> Result<Self> {
        // SAFETY: owned COM references, UI thread. No rendering device needed
        // for an existing DXGI swap chain. The target retains its root visual.
        unsafe {
            let chain: IDXGISwapChain1 = content.cast()?;
            let gpu: ID3D11Device = chain.GetDevice()?;
            let device: IDCompositionDevice = DCompositionCreateDevice3(None)?;
            let target = device.CreateTargetForHwnd(window.hwnd, true)?;
            let root = device.CreateVisual()?;
            root.SetContent(content)?;
            target.SetRoot(&root)?;
            device.Commit()?;
            Ok(Self {
                device,
                target,
                root,
                chain,
                gpu,
            })
        }
    }
    pub fn check(&self, content: &IUnknown) -> Result<()> {
        // SAFETY: read-only device status on a retained D3D11 device.
        unsafe {
            self.gpu.GetDeviceRemovedReason()?;
        }
        // SAFETY: querying owned interfaces only. Never access back buffers.
        if !unsafe { self.device.CheckDeviceState()? }.as_bool()
            || self.chain != content.cast::<IDXGISwapChain1>()?
        {
            return Err("composition device lost. Reopen the file".into());
        }
        Ok(())
    }
    pub fn inspect(&self, mode: mpv_backend::Output) -> Result<()> {
        let hdr = matches!(mode, mpv_backend::Output::Pq { .. });
        let space = if hdr {
            DXGI_COLOR_SPACE_RGB_FULL_G2084_NONE_P2020
        } else {
            DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709
        };
        // SAFETY: read-only queries on the owned chain. mpv retains exclusive
        // control over SetColorSpace1, ResizeBuffers and Present.
        unsafe {
            let d = self.chain.GetDesc1()?;
            let has_hwnd = self
                .chain
                .GetDesc()
                .map(|desc| !desc.OutputWindow.is_invalid())
                .ok();
            let supported = self
                .chain
                .cast::<IDXGISwapChain3>()?
                .CheckColorSpaceSupport(space)?
                & 1
                != 0;
            eprintln!(
                "event=swapchain api=d3d11 format={} buffers={} effect={} pixels={}x{} requested_space={} present_supported={supported} output_hwnd={has_hwnd:?} alpha={}",
                d.Format.0,
                d.BufferCount,
                d.SwapEffect.0,
                d.Width,
                d.Height,
                space.0,
                d.AlphaMode.0
            );
            if !supported || (hdr && d.Format != DXGI_FORMAT_R10G10B10A2_UNORM) {
                return Err("unsupported output format or colour space".into());
            }
        }
        Ok(())
    }
    pub fn presents(&self) -> Result<u32> {
        // SAFETY: read-only query on the retained DXGI object.
        Ok(unsafe { self.chain.GetLastPresentCount()? })
    }
    pub fn size(&self) -> Result<(u32, u32)> {
        // SAFETY: read-only query on the retained DXGI object.
        let desc = unsafe { self.chain.GetDesc1()? };
        Ok((desc.Width, desc.Height))
    }
}
impl Drop for Composition {
    fn drop(&mut self) {
        // SAFETY: detach the visual tree before releasing the player and HWND.
        unsafe {
            let _ = self.target.SetRoot(None);
            let _ = self.device.Commit();
        }
    }
}
