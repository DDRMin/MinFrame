use super::Result;
use windows::{
    Win32::{
        Foundation::*,
        Graphics::{
            Direct3D11::ID3D11Device,
            DirectComposition::*,
            Dxgi::{Common::*, IDXGISwapChain1, IDXGISwapChain3},
            Gdi::*,
        },
        System::{Com::*, LibraryLoader::GetModuleHandleW},
        UI::{HiDpi::*, WindowsAndMessaging::*},
    },
    core::{Error, IUnknown, Interface, w},
};

pub(super) const WAKE: u32 = WM_APP + 1;
pub(super) const RESIZE: u32 = WM_APP + 2;
pub(super) const DISPLAY: u32 = WM_APP + 3;
pub(super) const SAMPLE: usize = 1;
pub(super) const FINISH: usize = 2;
struct Apartment;
impl Drop for Apartment {
    fn drop(&mut self) {
        // SAFETY: paired successful initialization on this thread.
        unsafe { CoUninitialize() }
    }
}

pub(super) struct Window {
    pub hwnd: HWND,
    _com: Apartment,
}
impl Window {
    pub fn new() -> Result<Self> {
        // SAFETY: single startup on the UI thread. Strings and procedure are
        // static, the background brush is stock, no userdata pointers escape.
        unsafe {
            SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2)?;
            CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
            let com = Apartment;
            let instance = HINSTANCE(GetModuleHandleW(None)?.0);
            let class = WNDCLASSW {
                hInstance: instance,
                lpszClassName: w!("MinFrame.Window"),
                lpfnWndProc: Some(procedure),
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
                w!("MinFrame   ·   Space  Play/Pause    ← →  Seek    ↑ ↓  Volume    F  Fullscreen"),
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
            Ok(Self { hwnd, _com: com })
        }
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
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

unsafe extern "system" fn procedure(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    // SAFETY: Windows supplies the HWND and message parameters. The DPI RECT
    // is borrowed only during WM_DPICHANGED, never queued as a pointer.
    unsafe {
        match msg {
            WM_CLOSE | WM_DESTROY => PostQuitMessage(0),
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
            }
            _ => return DefWindowProcW(h, msg, w, l),
        }
        LRESULT(0)
    }
}

pub(super) struct Composition {
    target: IDCompositionTarget,
    chain: IDXGISwapChain1,
    gpu: ID3D11Device,
    device: IDCompositionDevice,
}
impl Composition {
    pub fn attach(window: &Window, content: &IUnknown) -> Result<Self> {
        // SAFETY: owned COM references, UI thread. No rendering device needed
        // for an existing DXGI swap chain. The target retains its root visual.
        unsafe {
            let chain: IDXGISwapChain1 = content.cast()?;
            let gpu: ID3D11Device = chain.GetDevice()?;
            let device: IDCompositionDevice = DCompositionCreateDevice2(None)?;
            let target = device.CreateTargetForHwnd(window.hwnd, true)?;
            let root = device.CreateVisual()?;
            root.SetContent(content)?;
            target.SetRoot(&root)?;
            device.Commit()?;
            Ok(Self {
                device,
                target,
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
            let supported = self
                .chain
                .cast::<IDXGISwapChain3>()?
                .CheckColorSpaceSupport(space)?
                & 1
                != 0;
            eprintln!(
                "event=swapchain api=d3d11 format={} buffers={} effect={} pixels={}x{} requested_space={} present_supported={supported}",
                d.Format.0, d.BufferCount, d.SwapEffect.0, d.Width, d.Height, space.0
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
