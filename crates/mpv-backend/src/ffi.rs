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
    error_string:fn(i32)->Text,
    free:fn(Handle)->(),
    wait_event:fn(Handle,f64)->*const RawEvent,
    set_wakeup_callback:fn(Handle,Option<Callback>,Handle)->(),
    request_log_messages:fn(Handle,Text)->i32,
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

/// Single-threaded libmpv session. Only the notification runs on foreign threads.
pub struct Player {
    api: Api,
    handle: Handle,
    wake: Box<Wake>,
    chain: Option<IUnknown>,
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
        settings: Settings,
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
        };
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
            p.check(
                (p.api.request_log_messages)(handle, c"warn".as_ptr()),
                c"log",
            )?;
            p.check((p.api.initialize)(handle), c"initialize")?;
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
impl Playback for Player {
    fn open(&mut self, media: &Media) -> Result<(), String> {
        self.command(&["loadfile", media.path(), "replace"])
    }
    fn send(&mut self, command: Command) -> Result<(), String> {
        match command.validate()? {
            Command::Pause(on) => self.command(&["set", "pause", if on { "yes" } else { "no" }]),
            Command::Seek(seconds) => {
                self.command(&["seek", &seconds.to_string(), "relative+exact"])
            }
            Command::Volume(percent) => self.command(&["set", "volume", &percent.to_string()]),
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
                        eprintln!(
                            "level={:?} module={:?} message={:?}",
                            CStr::from_ptr(log.level),
                            CStr::from_ptr(log.module),
                            CStr::from_ptr(log.text)
                        );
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
    fn api_and_size() {
        assert!(compatible(0x20007).is_ok());
        assert!(compatible(0x20006).is_err());
        assert!(compatible(0x30000).is_err());
        assert!(dimensions((0, 720)).is_err());
    }
}
