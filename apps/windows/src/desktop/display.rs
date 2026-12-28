//! Inspect the monitor containing the largest part of the host window.
//! A composition swap chain has no OutputWindow of its own.
use super::Result;
use mpv_backend::Output;
use windows::{
    Win32::{
        Devices::Display::*,
        Foundation::*,
        Graphics::{
            Dxgi::{Common::*, *},
            Gdi::*,
        },
        System::{SystemInformation::*, Threading::*},
    },
    core::Interface,
};

pub(super) fn verify_native() -> Result<()> {
    let mut guest = IMAGE_FILE_MACHINE_UNKNOWN;
    let mut host = IMAGE_FILE_MACHINE_UNKNOWN;
    // SAFETY: current-process pseudo-handle and writable machine identifiers.
    unsafe {
        IsWow64Process2(GetCurrentProcess(), &mut guest, Some(&mut host))?;
    }
    if guest != IMAGE_FILE_MACHINE_UNKNOWN || host != IMAGE_FILE_MACHINE_AMD64 {
        return Err("native AMD64 Windows required".into());
    }
    eprintln!("event=architecture machine=amd64 wow64=false");
    Ok(())
}

fn select(pq: bool, peak: f32, white: Option<u32>) -> Output {
    if pq && (80.0..=10000.0).contains(&peak) {
        Output::Pq {
            peak: peak.round() as u32,
            white: white.filter(|n| (10..=10000).contains(n)),
        }
    } else {
        Output::Sdr
    }
}
fn wide(s: &[u16]) -> &[u16] {
    &s[..s.iter().position(|v| *v == 0).unwrap_or(s.len())]
}

#[derive(Default, Debug)]
struct PathInfo {
    hz: Option<f64>,
    advanced: Option<bool>,
    white_level: Option<u32>,
}
fn white_nits(level: u32) -> u32 {
    // DISPLAYCONFIG_SDR_WHITE_LEVEL uses a scale of 1000 for 80 cd/m².
    ((u64::from(level) * 80 + 500) / 1000) as u32
}
fn path_info(name: &[u16]) -> Option<PathInfo> {
    // SAFETY: query active paths only. Counts come from Windows, both buffers
    // have that capacity. Each repr(C) request starts with its matching header.
    unsafe {
        let (mut n, mut m) = (0, 0);
        GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut n, &mut m)
            .ok()
            .ok()?;
        let mut paths = vec![DISPLAYCONFIG_PATH_INFO::default(); n as usize];
        let mut modes = vec![DISPLAYCONFIG_MODE_INFO::default(); m as usize];
        QueryDisplayConfig(
            QDC_ONLY_ACTIVE_PATHS,
            &mut n,
            paths.as_mut_ptr(),
            &mut m,
            modes.as_mut_ptr(),
            None,
        )
        .ok()
        .ok()?;
        let mut result = None;
        for path in paths.iter().take(n as usize) {
            let mut source = DISPLAYCONFIG_SOURCE_DEVICE_NAME {
                header: DISPLAYCONFIG_DEVICE_INFO_HEADER {
                    r#type: DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME,
                    size: size_of::<DISPLAYCONFIG_SOURCE_DEVICE_NAME>() as u32,
                    adapterId: path.sourceInfo.adapterId,
                    id: path.sourceInfo.id,
                },
                ..Default::default()
            };
            if DisplayConfigGetDeviceInfo(&mut source.header) != 0
                || wide(&source.viewGdiDeviceName) != wide(name)
            {
                continue;
            }
            if result.is_some() {
                return None;
            } // ambiguous clone topology
            let t = path.targetInfo;
            let header = |kind, size| DISPLAYCONFIG_DEVICE_INFO_HEADER {
                r#type: kind,
                size,
                adapterId: t.adapterId,
                id: t.id,
            };
            let mut white = DISPLAYCONFIG_SDR_WHITE_LEVEL {
                header: header(
                    DISPLAYCONFIG_DEVICE_INFO_GET_SDR_WHITE_LEVEL,
                    size_of::<DISPLAYCONFIG_SDR_WHITE_LEVEL>() as u32,
                ),
                ..Default::default()
            };
            let mut color = DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO {
                header: header(
                    DISPLAYCONFIG_DEVICE_INFO_GET_ADVANCED_COLOR_INFO,
                    size_of::<DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO>() as u32,
                ),
                ..Default::default()
            };
            let rate = t.refreshRate;
            result = Some(PathInfo {
                hz: (rate.Denominator > 0 && rate.Numerator > 0)
                    .then_some(rate.Numerator as f64 / rate.Denominator as f64),
                advanced: (DisplayConfigGetDeviceInfo(&mut color.header) == 0)
                    .then_some(color.Anonymous.value & 2 != 0),
                white_level: (DisplayConfigGetDeviceInfo(&mut white.header) == 0)
                    .then_some(white.SDRWhiteLevel),
            });
        }
        result
    }
}

pub(super) fn monitor(hwnd: HWND) -> HMONITOR {
    // SAFETY: borrowed UI-thread window. The monitor is an opaque identity.
    unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) }
}
pub(super) fn query(monitor: HMONITOR) -> Output {
    match describe(monitor) {
        Ok(mode) => mode,
        Err(e) => {
            eprintln!("event=display mode=unknown fallback=sdr error={e:?}");
            Output::Sdr
        }
    }
}
fn describe(monitor: HMONITOR) -> Result<Output> {
    // SAFETY: owned factory, adapters and outputs, queried on the UI thread.
    // Recreate the factory on topology changes so descriptors cannot go stale.
    unsafe {
        let factory: IDXGIFactory1 = CreateDXGIFactory1()?;
        for a in 0.. {
            let Ok(adapter) = factory.EnumAdapters1(a) else {
                break;
            };
            for n in 0.. {
                let Ok(output) = adapter.EnumOutputs(n) else {
                    break;
                };
                let Ok(output) = output.cast::<IDXGIOutput6>() else {
                    continue;
                };
                let Ok(d) = output.GetDesc1() else { continue };
                if d.Monitor != monitor || !d.AttachedToDesktop.as_bool() {
                    continue;
                }
                let info = path_info(&d.DeviceName).unwrap_or_default();
                let pq = d.ColorSpace == DXGI_COLOR_SPACE_RGB_FULL_G2084_NONE_P2020;
                let white = info.white_level.map(white_nits);
                let mode = select(pq && info.advanced != Some(false), d.MaxLuminance, white);
                let area = d.DesktopCoordinates;
                eprintln!(
                    "event=display pixels={}x{} hz={:?} advanced={:?} desktop_pq={} dxgi_space={} bpc={} max_nits={} min_nits={} white_nits={white:?} white_level={:?} target={mode:?}",
                    area.right - area.left,
                    area.bottom - area.top,
                    info.hz,
                    info.advanced,
                    pq,
                    d.ColorSpace.0,
                    d.BitsPerColor,
                    d.MaxLuminance,
                    d.MinLuminance,
                    info.white_level
                );
                return Ok(mode);
            }
        }
    }
    Err("active monitor not available via DXGI 1.6".into())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scale_and_filter_windows_white() {
        assert_eq!(white_nits(1000), 80);
        assert_eq!(white_nits(2538), 203);
        for invalid in [0, u32::MAX] {
            assert_eq!(
                select(true, 600., Some(white_nits(invalid))),
                Output::Pq {
                    peak: 600,
                    white: None
                }
            );
        }
    }
    #[test]
    fn desktop_pq_and_valid_peak_required() {
        assert_eq!(select(false, 600., Some(80)), Output::Sdr);
        assert_eq!(select(true, f32::NAN, None), Output::Sdr);
        assert_eq!(select(true, 0., None), Output::Sdr);
        assert_eq!(
            select(true, 601.4, Some(203)),
            Output::Pq {
                peak: 601,
                white: Some(203)
            }
        );
    }
}
