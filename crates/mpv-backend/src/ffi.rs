//! Audited subset of mpv/client.h, API 2.7, Windows LLP64.
use crate::loader::Library;
use player_core::{Command, Event, Kernel, Media, Playback, Settings};
use std::ffi::{CStr, CString, c_char, c_void};
use windows::core::{IUnknown, Interface};

type Handle = *mut c_void;
type Text = *const c_char;
type Callback = extern "C" fn(Handle);
#[repr(C)]
struct RawEvent {
    id: i32,
    error: i32,
    userdata: u64,
    data: Handle,
}
#[repr(C)]
struct EndPrefix {
    reason: i32,
    error: i32,
}
#[repr(C)]
struct LogPrefix {
    module: Text,
    level: Text,
    text: Text,
}
#[repr(C)]
struct Property {
    name: Text,
    format: i32,
    data: Handle,
}

macro_rules! api {
    ($($name:ident: fn($($arg:ty),*) -> $out:ty),+ $(,)?)=>{
        struct Api{
            $($name:unsafe extern "C" fn($($arg),*)->$out,)+
            _library:Library,
        }
        impl Api{
            fn load()->Result<Self,String>{
                let library=Library::open()?;
                Ok(Self{
                    $($name:{
                        let symbol=library.symbol(CStr::from_bytes_with_nul(concat!("mpv_",stringify!($name),"\0").as_bytes()).map_err(|e|e.to_string())?)?;
                        // SAFETY: exact client.h declaration below, pinned x64 module
                        // kept live in Api. Windows unsigned long is 32 bits.
                        unsafe{std::mem::transmute::<unsafe extern "system" fn()->isize,unsafe extern "C" fn($($arg),*)->$out>(symbol)}
                    },)+
                    _library:library,
                })
            }
        }
    }
}
api! {
    client_api_version:fn()->u32,
    create:fn()->Handle,
    initialize:fn(Handle)->i32,
    terminate_destroy:fn(Handle)->(),
    set_option_string:fn(Handle,Text,Text)->i32,
    set_property_string:fn(Handle,Text,Text)->i32,
    get_property_string:fn(Handle,Text)->*mut c_char,
    get_property:fn(Handle,Text,i32,Handle)->i32,
    command:fn(Handle,*const Text)->i32,
    command_async:fn(Handle,u64,*const Text)->i32,
    error_string:fn(i32)->Text,
    free:fn(Handle)->(),
    wait_event:fn(Handle,f64)->*const RawEvent,
    set_wakeup_callback:fn(Handle,Option<Callback>,Handle)->(),
    request_log_messages:fn(Handle,Text)->i32,
    observe_property:fn(Handle,u64,Text,i32)->i32,
}

fn compatible(version: u32) -> Result<(), String> {
    if version >> 16 != 2 || version & 0xffff < 7 {
        return Err(format!(
            "need libmpv client API 2.7 or later 2.x, got {version:#x}"
        ));
    }
    Ok(())
}

fn kernel(k: &Kernel) -> &'static CStr {
    match k {
        Kernel::EwaLanczos => c"ewa_lanczos",
        Kernel::Spline36 => c"spline36",
        Kernel::Bicubic => c"bicubic",
        Kernel::Bilinear => c"bilinear",
    }
}

struct Wake {
    post: fn(usize),
    token: usize,
}
extern "C" fn wake(data: Handle) {
    // SAFETY: stable immutable Box registered by new and alive through
    // callback removal and termination. No mpv calls or borrowed UI state.
    let w = unsafe { &*data.cast::<Wake>() };
    let _ = std::panic::catch_unwind(|| (w.post)(w.token));
}

/// Render target selected by the host using the active desktop output.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Output {
    #[default]
    Sdr,
    /// Absolute luminance in cd/m² from Windows.
    Pq { peak: u32, white: Option<u32> },
}

/// Single-threaded libmpv session. Only the notification runs on foreign threads.
pub struct Player {
    api: Api,
    handle: Handle,
    wake: Box<Wake>,
    chain: Option<IUnknown>,
    drops: [Option<i64>; 2],
    seek_pending: bool,
}
impl Drop for Player {
    fn drop(&mut self) {
        // SAFETY: unique live client, including partial initialization.
        // Detach callbacks before blocking shutdown and unloading the DLL.
        unsafe {
            (self.api.set_wakeup_callback)(self.handle, None, std::ptr::null_mut());
            self.chain.take();
            (self.api.terminate_destroy)(self.handle);
        }
    }
}

impl Player {
    /// Initialize a composition VO before any media is opened. The notification
    /// function must only signal the event loop and return immediately.
    pub fn new(
        settings: &Settings,
        output: Output,
        size: (u32, u32),
        post: fn(usize),
        token: usize,
    ) -> Result<Self, String> {
        let api = Api::load()?;
        // SAFETY: these exports take no pointers and the library is live.
        let version = unsafe { (api.client_api_version)() };
        compatible(version)?;
        // SAFETY: create returns a fresh owned handle or null.
        let handle = unsafe { (api.create)() };
        if handle.is_null() {
            return Err("mpv_create failed".into());
        }
        let mut p = Self {
            api,
            handle,
            wake: Box::new(Wake { post, token }),
            chain: None,
            drops: [None; 2],
            seek_pending: false,
        };
        let hdr = matches!(output, Output::Pq { .. });
        let (peak, white) = match output {
            Output::Sdr => (None, None),
            Output::Pq { peak, white } => (Some(peak), white),
        };
        let nits = |n: Option<u32>| {
            CString::new(n.map_or_else(|| "auto".to_owned(), |v| v.to_string()))
                .map_err(|e| e.to_string())
        };
        let peak = nits(peak)?;
        let white = nits(white)?;
        let dimensions = dimensions(size)?;
        for (name, value) in [
            (c"config", c"no"),
            (c"load-scripts", c"no"),
            (c"scripts", c""),
            (c"osc", c"no"),
            (c"ytdl", c"no"),
            (c"input-default-bindings", c"no"),
            (c"input-builtin-bindings", c"no"),
            (c"load-commands", c"no"),
            (c"input-vo-keyboard", c"no"),
            (c"autoload-files", c"no"),
            (c"access-references", c"no"),
            (c"load-auto-profiles", c"no"),
            (c"idle", c"yes"),
            (c"force-window", c"immediate"),
            (c"vo", c"gpu-next"),
            (c"gpu-api", c"d3d11"),
            (c"gpu-context", c"d3d11"),
            (c"d3d11-output-mode", c"composition"),
            (c"d3d11-composition-size", &dimensions),
            (c"d3d11-output-format", c"rgb10_a2"),
            (c"d3d11-output-csp", if hdr { c"pq" } else { c"srgb" }),
            (c"target-colorspace-hint", if hdr { c"yes" } else { c"no" }),
            (c"target-prim", if hdr { c"bt.2020" } else { c"bt.709" }),
            (c"target-trc", if hdr { c"pq" } else { c"auto" }),
            (c"target-peak", &peak),
            (c"hdr-reference-white", &white),
            (c"hwdec", c"auto"),
            (c"ao", c"wasapi"),
            (c"scale", kernel(&settings.scale)),
            (c"cscale", kernel(&settings.chroma)),
            (c"deband", if settings.deband { c"yes" } else { c"no" }),
        ] {
            p.check(
                // SAFETY: mpv copies both strings during this call before initialization.
                unsafe { (p.api.set_option_string)(handle, name.as_ptr(), value.as_ptr()) },
                name,
            )?;
        }
        // SAFETY: live client, static log level, then exactly one initialization.
        unsafe {
            p.check((p.api.request_log_messages)(handle, c"v".as_ptr()), c"log")?;
            p.check((p.api.initialize)(handle), c"initialize")?;
        }
        for (id, name) in [(1, c"frame-drop-count"), (2, c"decoder-frame-drop-count")] {
            p.check(
                // SAFETY: static name, MPV_FORMAT_INT64 and a client-local reply ID.
                unsafe { (p.api.observe_property)(handle, id, name.as_ptr(), 4) },
                name,
            )?;
        }
        let raw = p.address()? as Handle;
        // SAFETY: the pinned build's force-window=immediate creates the VO
        // synchronously. At this idle point there is no file, reconfiguration,
        // input, script or other client to tear it down. Take our own AddRef
        // now, never dereference a later address during playback.
        p.chain = unsafe { IUnknown::from_raw_borrowed(&raw) }.cloned();
        if p.chain.is_none() {
            return Err("D3D11 composition swap chain unavailable".into());
        }
        // Capture the engine's SetColorSpace1 result at initialization only.
        // No file has been opened, so there are no transport events to retain.
        while let Some(event) = p.next_event()? {
            if event == Event::Shutdown {
                return Err("mpv stopped during startup".into());
            }
        }
        // SAFETY: live initialized handle and static level string.
        let log_status = unsafe { (p.api.request_log_messages)(handle, c"warn".as_ptr()) };
        p.check(log_status, c"log")?;
        // SAFETY: the box allocation is stable even if Player moves.
        unsafe {
            (p.api.set_wakeup_callback)(
                handle,
                Some(wake),
                std::ptr::from_ref(p.wake.as_ref()).cast_mut().cast(),
            )
        }
        eprintln!(
            "event=initialized engine={:?} vo={:?} api={}.{}",
            p.property(c"mpv-version"),
            p.property(c"current-vo"),
            version >> 16,
            version & 0xffff
        );
        Ok(p)
    }
    fn check(&self, status: i32, op: &CStr) -> Result<(), String> {
        if status < 0 {
            // SAFETY: mpv_error_string returns a static terminated string.
            let text = unsafe { CStr::from_ptr((self.api.error_string)(status)) };
            return Err(format!("{op:?}: {text:?} ({status})"));
        }
        Ok(())
    }
    fn address(&self) -> Result<i64, String> {
        let mut address = 0i64;
        self.check(
            // SAFETY: MPV_FORMAT_INT64 writes exactly one i64, valid during the call.
            unsafe {
                (self.api.get_property)(
                    self.handle,
                    c"display-swapchain".as_ptr(),
                    4,
                    std::ptr::from_mut(&mut address).cast(),
                )
            },
            c"display-swapchain",
        )?;
        Ok(address)
    }
    /// The application may bind the chain to DirectComposition, never present it.
    pub fn swap_chain(&self) -> Result<&IUnknown, String> {
        let chain = self.chain.as_ref().ok_or("missing swap chain")?;
        if self.address()? != chain.as_raw() as i64 {
            return Err("swap chain replaced. Reopen media to recreate the session".into());
        }
        Ok(chain)
    }
    fn property(&self, name: &CStr) -> Option<String> {
        // SAFETY: copy the returned allocation then free it with the same DLL.
        unsafe {
            let data = (self.api.get_property_string)(self.handle, name.as_ptr());
            if data.is_null() {
                return None;
            }
            let value = CStr::from_ptr(data).to_string_lossy().into_owned();
            (self.api.free)(data.cast());
            Some(value)
        }
    }
    /// Engine-reported counts. Keep the last known values when tracks disappear at EOF.
    pub fn drops(&self) -> [Option<i64>; 2] {
        self.drops
    }

    /// Return playback speed as a multiplier when readable.
    pub fn speed(&self) -> Option<f64> {
        self.property(c"speed")?.parse().ok()
    }
    /// Submit one interactive seek without stalling Win32 dispatch. Key repeat
    /// cannot queue additional work until mpv replies.
    pub fn seek_interactive(&mut self, seconds: i32) -> Result<(), String> {
        Command::Seek(seconds).validate()?;
        if self.seek_pending {
            return Ok(());
        }
        let offset = CString::new(seconds.to_string()).map_err(|e| e.to_string())?;
        let args = [
            c"seek".as_ptr(),
            offset.as_ptr(),
            c"relative+exact".as_ptr(),
            std::ptr::null(),
        ];
        // SAFETY: mpv parses the null-terminated argv before returning. The
        // only retained identifier is a numeric cookie, never a Rust address.
        let status = unsafe { (self.api.command_async)(self.handle, 3, args.as_ptr()) };
        self.check(status, c"seek")?;
        self.seek_pending = true;
        Ok(())
    }
    /// Check renderer feedback before continuing an HDR session.
    pub fn targets_pq(&self) -> bool {
        self.property(c"video-target-params/gamma").as_deref() == Some("pq")
            && self.property(c"video-target-params/primaries").as_deref() == Some("bt.2020")
    }

    /// Restore a position after a presentation reset, once the file has loaded.
    pub fn resume_at(&mut self, seconds: f64) -> Result<(), String> {
        if !seconds.is_finite() || seconds < 0.0 {
            return Err("invalid resume position".into());
        }
        self.command(&["seek", &seconds.to_string(), "absolute+exact"])
    }

    /// Emit one opt-in capability report from the current DLL.
    pub fn capabilities(&self) {
        for key in [
            c"mpv-version",
            c"ffmpeg-version",
            c"option-info/vo/choices",
            c"option-info/gpu-api/choices",
            c"option-info/gpu-context/choices",
            c"option-info/d3d11-output-csp/choices",
            c"option-info/tone-mapping/choices",
            c"option-info/target-trc/choices",
        ] {
            eprintln!(
                "event=capability key={key:?} value={:?}",
                self.property(key)
            );
        }
    }
    /// Snapshot stream and renderer metadata. No player property is synthesized.
    pub fn describe(&self) {
        let decoder = self.decoder();
        let path = decode_path(decoder.as_deref());
        let pixel = self.property(c"video-params/pixelformat");
        let hw_pixel = self.property(c"video-params/hw-pixelformat");
        let depth = surface_depth(hw_pixel.as_deref().or(pixel.as_deref()));
        eprintln!(
            "event=decode path={path} surface_bits={depth:?} pixel={pixel:?} hw_pixel={hw_pixel:?}"
        );
        for key in [
            c"filename",
            c"current-tracks/video/codec",
            c"current-tracks/video/codec-profile",
            c"video-params/w",
            c"video-params/h",
            c"container-fps",
            c"hwdec-current",
            c"hwdec-interop",
            c"current-vo",
            c"gpu-api",
            c"gpu-context",
            c"video-params/colormatrix",
            c"video-params/colorlevels",
            c"video-params/primaries",
            c"video-params/gamma",
            c"video-params/max-luma",
            c"video-params/max-cll",
            c"video-params/max-fall",
            c"video-target-params/primaries",
            c"video-target-params/gamma",
            c"video-target-params/max-luma",
            c"current-ao",
            c"current-tracks/audio/codec",
            c"audio-out-params/samplerate",
            c"audio-out-params/channels",
            c"display-fps",
            c"estimated-display-fps",
        ] {
            eprintln!("event=property key={key:?} value={:?}", self.property(key));
        }
    }
    /// Point sample. A/V sync is in seconds and unavailable without both streams.
    pub fn sample(&self) {
        eprintln!(
            "event=sample position={:?} avsync={:?} speed={:?} drops={:?} decoder_drops={:?}",
            self.position(),
            self.property(c"avsync").and_then(|s| s.parse::<f64>().ok()),
            self.speed(),
            self.drops[0],
            self.drops[1]
        );
    }
    /// Actual decoder selection after playback restart, including software fallback.
    pub fn decoder(&self) -> Option<String> {
        self.property(c"hwdec-current")
    }
    /// Active audio driver, if the file has an audio track and output opened.
    pub fn audio_output(&self) -> Option<String> {
        self.property(c"current-ao")
    }
    /// Read back a transport property for smoke verification.
    pub fn paused(&self) -> bool {
        self.property(c"pause").as_deref() == Some("yes")
    }
    /// Current software volume in percent.
    pub fn volume(&self) -> Option<f64> {
        self.property(c"volume")?.parse().ok()
    }
    /// Current playback time in seconds.
    pub fn position(&self) -> Option<f64> {
        self.property(c"time-pos")?.parse().ok()
    }
    /// Change the VO dimensions in physical pixels. mpv owns ResizeBuffers.
    pub fn resize(&mut self, size: (u32, u32)) -> Result<(), String> {
        let size = dimensions(size)?;
        // SAFETY: synchronous property setter borrows both strings only for this call.
        self.check(
            unsafe {
                (self.api.set_property_string)(
                    self.handle,
                    c"d3d11-composition-size".as_ptr(),
                    size.as_ptr(),
                )
            },
            c"resize",
        )
    }
    fn command(&mut self, args: &[&str]) -> Result<(), String> {
        let args = args
            .iter()
            .map(|s| CString::new(*s))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        let pointers: Vec<_> = args
            .iter()
            .map(|s| s.as_ptr())
            .chain([std::ptr::null()])
            .collect();
        // SAFETY: NULL-terminated argv backed by live CStrings until synchronous return.
        self.check(
            unsafe { (self.api.command)(self.handle, pointers.as_ptr()) },
            &args[0],
        )
    }
}
fn dimensions((width, height): (u32, u32)) -> Result<CString, String> {
    if width == 0 || height == 0 {
        return Err("empty composition surface".into());
    }
    CString::new(format!("{width}x{height}")).map_err(|e| e.to_string())
}
fn decode_path(method: Option<&str>) -> &'static str {
    match method {
        Some("no") => "software",
        Some(s) if s.ends_with("-copy") => "copy-back",
        Some("d3d11va" | "nvdec" | "vaapi" | "vulkan" | "dxva2") => "native",
        _ => "unknown",
    }
}
fn surface_depth(pixel: Option<&str>) -> Option<u8> {
    match pixel? {
        "nv12" | "yuv420p" | "yuvj420p" | "yuv444p" => Some(8),
        "p010" | "p010le" | "yuv420p10" | "yuv420p10le" => Some(10),
        _ => None,
    }
}
impl Playback for Player {
    fn open(&mut self, media: &Media) -> Result<(), String> {
        self.drops = [None; 2];
        self.command(&["loadfile", media.path(), "replace"])
    }
    fn send(&mut self, command: Command) -> Result<(), String> {
        match command.validate()? {
            Command::Pause(on) => self.command(&["set", "pause", if on { "yes" } else { "no" }]),
            Command::Seek(seconds) => {
                self.command(&["seek", &seconds.to_string(), "relative+exact"])
            }
            Command::Volume(percent) => self.command(&["set", "volume", &percent.to_string()]),
            Command::Speed(steps) => {
                self.command(&["set", "speed", &(f64::from(steps) / 4.0).to_string()])
            }
        }
    }
    fn next_event(&mut self) -> Result<Option<Event>, String> {
        loop {
            // SAFETY: only this owner drains events. client.h guarantees data
            // through the next wait_event. Copy payloads before looping.
            let e = unsafe { &*(self.api.wait_event)(self.handle, 0.0) };
            match e.id {
                0 => return Ok(None),
                1 => return Ok(Some(Event::Shutdown)),
                2 => {
                    // SAFETY: LOG_MESSAGE carries three terminated strings first.
                    unsafe {
                        let log = &*e.data.cast::<LogPrefix>();
                        let level = CStr::from_ptr(log.level);
                        let text = CStr::from_ptr(log.text);
                        if matches!(level.to_bytes(), b"v" | b"info" | b"status")
                            && !text
                                .to_bytes()
                                .starts_with(b"Swapchain successfully configured")
                        {
                            continue;
                        }
                        eprintln!(
                            "level={:?} module={:?} message={:?}",
                            level,
                            CStr::from_ptr(log.module),
                            text
                        );
                    }
                }
                5 if e.userdata == 3 => {
                    self.seek_pending = false;
                    if let Err(error) = self.check(e.error, c"seek") {
                        eprintln!("level=warn event=seek_failed error={error:?}");
                    }
                }
                7 => {
                    // SAFETY: END_FILE carries the reason and error at this prefix.
                    let end = unsafe { &*e.data.cast::<EndPrefix>() };
                    self.check(end.error, c"end-file")?;
                    if end.reason != 0 {
                        return Err(format!("unexpected end-file reason {}", end.reason));
                    }
                    return Ok(Some(Event::End));
                }
                8 => return Ok(Some(Event::Loaded)),
                17 => return Ok(Some(Event::VideoChanged)),
                21 => return Ok(Some(Event::Restart)),
                22 if matches!(e.userdata, 1 | 2) && !e.data.is_null() => {
                    // SAFETY: PROPERTY_CHANGE carries mpv_event_property. Copy its
                    // value only for MPV_FORMAT_INT64 before the next wait.
                    unsafe {
                        let change = &*e.data.cast::<Property>();
                        if change.format == 4 && !change.data.is_null() {
                            self.drops[e.userdata as usize - 1] = Some(*change.data.cast::<i64>());
                        }
                    }
                }
                24 => return Err("libmpv event queue overflow".into()),
                _ => continue,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn path_and_depth_are_conservative() {
        assert_eq!(decode_path(Some("d3d11va-copy")), "copy-back");
        assert_eq!(decode_path(Some("d3d11va")), "native");
        assert_eq!(decode_path(Some("no")), "software");
        assert_eq!(decode_path(None), "unknown");
        assert_eq!(surface_depth(Some("p010")), Some(10));
        assert_eq!(surface_depth(Some("d3d11")), None);
    }
    #[test]
    fn api_and_size() {
        assert!(compatible(0x20007).is_ok());
        assert!(compatible(0x20006).is_err());
        assert!(compatible(0x30000).is_err());
        assert!(dimensions((0, 720)).is_err());
    }
}
