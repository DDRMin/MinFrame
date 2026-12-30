//! UI-thread dispatcher. Window callbacks only see scalar flags and the UIA snapshot.
mod access;
mod display;
mod drawing;
mod frontend;
mod glass;
mod memory;
mod overlay;
mod playlist;
mod shell;
mod taskbar;
mod window;
use frontend::{Frontend, Request};
use memory::Profiler;
use mpv_backend::{Output, Player};
use player_core::ui::Stage;
use player_core::{Command, Event, Media, Playback, Settings, State};
use playlist::Playlist;
use std::time::Instant;
use window::{Composition, DISPLAY, FINISH, RESIZE, SAMPLE, WAKE, Window};
use windows::{
    Win32::{Foundation::*, UI::WindowsAndMessaging::*},
    core::Error,
};

const WM_APP_TEST_RESET: u32 = WM_APP + 11;
const WM_APP_TEST_REPORT: u32 = WM_APP + 12;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Default)]
pub(super) struct Options {
    pub smoke: bool,
    pub diagnostics: bool,
    pub idle: bool,
    pub memory: bool,
    pub recover: bool,
    pub resume: Option<(f64, bool)>,
}

// Field order matters. Detach the visual and release COM references before
// mpv teardown. The caller keeps the window and its apartment alive longer.
struct Session {
    view: Composition,
    player: Player,
    output: Output,
    requested_sub_pos: u8,
}
impl Session {
    fn create(
        window: &Window,
        settings: &Settings,
        output: Output,
        profile: &Profiler,
    ) -> Result<Self> {
        let size = window.size()?;
        let player = Player::new(settings, output, size, notify, window.hwnd.0 as usize)?;
        profile.record("engine");
        let view = Composition::attach(window, player.swap_chain()?)?;
        view.inspect(output)?;
        Ok(Self {
            view,
            player,
            output,
            requested_sub_pos: 100,
        })
    }
    fn new(
        window: &Window,
        settings: &Settings,
        output: Output,
        profile: &Profiler,
    ) -> Result<Self> {
        match Self::create(window, settings, output, profile) {
            Err(error) if output != Output::Sdr => {
                eprintln!("event=hdr_unavailable error={error:?} fallback=sdr");
                Self::create(window, settings, Output::Sdr, profile)
            }
            r => r,
        }
    }
    fn check(&self) -> Result<()> {
        self.view.check(self.player.swap_chain()?)
    }
}

#[derive(Default)]
struct Transport {
    state: State,
    speed: u16,
    volume: u8,
    restore: Option<(f64, bool)>,
    seek: Option<(Instant, f64)>,
    seek_confirmed: bool,
    reset: bool,
}

fn save_for_update(token: u128, media: Option<&Media>, player: &mut Player) -> Result<()> {
    use crate::handoff;
    use windows::Win32::System::Memory::*;
    let paused = player.paused();
    if media.is_some() {
        player.send(Command::Pause(true))?;
    }
    let save = || -> Result<()> {
        let data = if let Some(file) = media {
            let seconds = player
                .position()
                .filter(|t| t.is_finite() && *t >= 0.)
                .ok_or("no playback position")?;
            let state = if paused { "paused" } else { "playing" };
            format!("{state}:{seconds}\n{}", file.path())
        } else {
            "idle".to_owned()
        };
        let mut bytes = vec![0u8; handoff::SIZE];
        if data.len() >= bytes.len() {
            return Err("path too long".into());
        }
        bytes[..data.len()].copy_from_slice(data.as_bytes());
        let buffer = bytes.as_mut_slice().try_into()?;
        // SAFETY: open only a session-local object with a fixed prefix and a
        // numeric nonce. The handle is closed after the synchronous transfer.
        unsafe {
            let handle = OpenFileMappingW(FILE_MAP_WRITE.0, false, &handoff::name(token))?;
            let result = handoff::transfer(handle, buffer, true);
            CloseHandle(handle)?;
            result?;
        }
        Ok(())
    };
    let result = save();
    if result.is_err() && media.is_some() && !paused {
        player.send(Command::Pause(false))?;
    }
    result
}

pub(super) fn run(files: Vec<Media>, settings: Settings, mut options: Options) -> Result<()> {
    let start = Instant::now();
    let profile = Profiler(options.memory.then_some(start));
    profile.record("entry");
    display::verify_native()?;
    let mut window = Window::new(
        !options.diagnostics
            && !options.smoke
            && !options.idle
            && !options.recover
            && !options.memory,
    )?;
    let mut monitor = display::monitor(window.hwnd);
    let mut output = display::query(monitor);
    profile.record("window");
    let mut session = Session::new(&window, &settings, output, &profile)?;
    let mut size = window.size()?;
    window.show();
    profile.record("attached");
    if options.diagnostics {
        session.player.capabilities();
        window.timer(SAMPLE, 1000)?;
    }
    if options.smoke || options.diagnostics {
        eprintln!(
            "event=cpu avx2={} avx512f={}",
            is_x86_feature_detected!("avx2"),
            is_x86_feature_detected!("avx512f")
        );
    }
    let mut fullscreen = None;
    if options.resume.is_some() {
        session.player.send(Command::Pause(true))?;
    }
    let mut transport = Transport {
        restore: options.resume.take(),
        speed: 100,
        volume: 100,
        ..Default::default()
    };
    let mut interactive = files.is_empty();
    let Playlist {
        mut files,
        current: mut index,
    } = if options.smoke || options.idle || options.memory || options.recover {
        Playlist::explicit(files)
    } else {
        Playlist::discover(files)
    };
    let mut front = Frontend::new(&settings, &files, options.diagnostics);
    let mut active = !files.is_empty();
    let mut failure = None;
    let mut selected = false;
    'playlist: loop {
        let mut awaiting_start = std::mem::take(&mut selected);
        let opened = Instant::now();
        transport.state = if active { State::Loading } else { State::Ended };
        transport.seek_confirmed = false;
        transport.reset = false;
        let mut initial = session.view.presents().ok();
        if active {
            front.start(index, &window, awaiting_start)?;
            session.player.open(&files[index])?;
        } else {
            front.ui.dismiss();
            front.ui.focus = None;
            front.ui.stage = if let Some(error) = failure.take() {
                front.ui.error = error;
                Stage::Error
            } else if files.is_empty() || front.ui.stage == Stage::Idle {
                Stage::Idle
            } else {
                Stage::Ended
            };
        }
        front.paint(&window, &mut session)?;
        if options.diagnostics {
            front.report()
        }
        let mut waiting = false;
        loop {
            let mut msg = MSG::default();
            // SAFETY: live MSG storage on the owning thread, no message filters.
            match unsafe { GetMessageW(&mut msg, None, 0, 0) }.0 {
                -1 => return Err(Error::from_thread().into()),
                0 => {
                    return if options.smoke || options.recover {
                        Err("test interrupted".into())
                    } else {
                        Ok(())
                    };
                }
                _ => (),
            }
            let mut rebuild = false;
            let player = &mut session.player;
            if msg.hwnd != window.hwnd {
                // SAFETY: child or system windows own their own timers and messages.
                unsafe {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
                continue;
            }
            if msg.message == crate::handoff::SAVE_AND_QUIT {
                let token =
                    u128::from(msg.wParam.0 as u64) | (u128::from(msg.lParam.0 as u64) << 64);
                let media = active.then(|| &files[index]);
                if save_for_update(token, media, player).is_ok() {
                    return Ok(());
                }
                // Leave playback running if the handoff could not be saved.
                continue;
            }
            let mut dirty = false;
            let sent = Instant::now();
            let request = if waiting {
                Request::Pass
            } else {
                match front.input(&msg, &window, player, &mut transport) {
                    Ok(req) => req,
                    Err(e) => {
                        eprintln!("event=control_error error={e:?}");
                        shell::alert(window.hwnd, &e.to_string());
                        notify(window.hwnd.0 as usize);
                        Request::None
                    }
                }
            };
            match request {
                Request::Quit => return Ok(()),
                Request::Open(_) | Request::Select(_) | Request::Stop => {
                    let replace = active;
                    match request {
                        Request::Open(paths) => {
                            let next = match front.selection(paths, &window, &mut session) {
                                Ok(next) => next,
                                Err(e) => {
                                    eprintln!("event=selection_error error={e:?}");
                                    shell::alert(window.hwnd, &e.to_string());
                                    notify(window.hwnd.0 as usize);
                                    continue;
                                }
                            };
                            selected = true;
                            files = next.files;
                            index = next.current;
                            active = true
                        }
                        Request::Select(i) => {
                            index = i;
                            active = i < files.len()
                        }
                        _ => {
                            // Keep the last local selection in memory for Reopen.
                            front.ui.stage = Stage::Idle;
                            active = false
                        }
                    }
                    interactive = true;
                    if replace {
                        // Manual replacement cancels the old client, including a slow open.
                        // It cannot deliver an old END_FILE into the new queue.
                        front.reset_view();
                        drop(session);
                        session = Session::new(&window, &settings, output, &profile)?;
                    }
                    front.playlist(&files);
                    transport.restore = None;
                    session.player.send(Command::Pause(false))?;
                    session.player.send(Command::Speed(transport.speed))?;
                    session.player.send(Command::Volume(transport.volume))?;
                    session.player.mute(front.ui.muted)?;
                    continue 'playlist;
                }
                Request::Toggle => {
                    window.toggle(&mut fullscreen)?;
                    front.ui.set_fullscreen(fullscreen.is_some());
                    front.paint(&window, &mut session)?;
                    continue;
                }
                Request::None => {
                    front.paint(&window, &mut session)?;
                    if options.diagnostics
                        && matches!(msg.message, WM_KEYDOWN | WM_RBUTTONUP | WM_LBUTTONUP)
                    {
                        eprintln!(
                            "event=ui_commit message={} latency_us={}",
                            msg.message,
                            sent.elapsed().as_micros()
                        );
                        front.report()
                    }
                    continue;
                }
                Request::Pass => (),
            }
            match msg.message {
                // Private desktop regression messages, inert outside diagnostic launches.
                WM_APP_TEST_RESET if options.diagnostics && active && !waiting => {
                    monitor = display::monitor(window.hwnd);
                    output = display::query(monitor);
                    transport.reset = false;
                    rebuild = true;
                }
                WM_APP_TEST_REPORT if options.diagnostics && !waiting => {
                    front.report();
                    player.sample();
                }
                WAKE => {
                    loop {
                        let event = match player.next_event() {
                            Ok(Some(event)) => event,
                            Ok(None) => break,
                            Err(e)
                                if interactive
                                    || (!options.diagnostics
                                        && !options.smoke
                                        && !options.recover
                                        && !options.idle) =>
                            {
                                eprintln!("event=media_error error={e:?}");
                                failure = Some(if e.contains("end-file") {
                                    "Unsupported or damaged media. Retry or open another file."
                                        .to_owned()
                                } else {
                                    e
                                });
                                active = false;
                                front.reset_view();
                                drop(session);
                                session = Session::new(&window, &settings, output, &profile)?;
                                continue 'playlist;
                            }
                            Err(e) => return Err(e.into()),
                        };
                        dirty = true;
                        transport.state.update(&event);
                        if matches!(event, Event::Restart | Event::VideoChanged)
                            && player
                                .swap_chain()
                                .map_or(true, |chain| session.view.check(chain).is_err())
                        {
                            rebuild = true;
                            break;
                        }
                        match event {
                            Event::Restart => {
                                // FILE_LOADED can precede decoded output. Keep the
                                // selection feedback until playback actually starts.
                                awaiting_start = false;
                                profile.record("restart");
                                let elapsed = start.elapsed().as_millis();
                                eprintln!(
                                    "event=restart elapsed_ms={elapsed} open_ms={} hwdec={:?} ao={:?} position={:?}",
                                    opened.elapsed().as_millis(),
                                    player.decoder(),
                                    player.audio_output(),
                                    player.position()
                                );
                                if let Some((sent, from)) = transport.seek.take() {
                                    let pos = player.position();
                                    transport.seek_confirmed = pos.is_some_and(|p| p >= from + 0.8);
                                    eprintln!(
                                        "event=seek_restart latency_us={} confirmed={}",
                                        sent.elapsed().as_micros(),
                                        transport.seek_confirmed
                                    );
                                }
                                let inspection = session.view.inspect(session.output);
                                if session.output != Output::Sdr
                                    && (inspection.is_err() || !player.targets_pq())
                                {
                                    eprintln!("event=hdr_target_unconfirmed fallback=sdr");
                                    output = Output::Sdr;
                                    rebuild = true;
                                    break;
                                }
                                inspection?;
                                if options.diagnostics {
                                    player.describe();
                                }
                                if let Some((seconds, paused)) = transport.restore.take() {
                                    player.resume_at(seconds)?;
                                    player.send(Command::Pause(paused))?;
                                    transport.state.paused(paused);
                                    eprintln!("event=restored seconds={seconds} paused={paused}");
                                } else if options.recover {
                                    options.recover = false;
                                    rebuild = true;
                                    break;
                                } else if options.smoke && !transport.seek_confirmed {
                                    smoke_controls(
                                        &window,
                                        &mut fullscreen,
                                        player,
                                        &mut transport,
                                    )?;
                                }
                            }
                            Event::VideoChanged | Event::SeekFailed => {}
                            Event::End => {
                                profile.record("eof");
                                let count = initial
                                    .zip(session.view.presents().ok())
                                    .map(|(a, b)| b.wrapping_sub(a));
                                let surface = session.view.size()?;
                                let [vo, decoder] = player.drops();
                                eprintln!(
                                    "event=eof presents={count:?} surface={surface:?} drops={vo:?} decoder_drops={decoder:?} elapsed_ms={}",
                                    start.elapsed().as_millis()
                                );
                                if options.smoke
                                    && (!transport.seek_confirmed
                                        || count.unwrap_or(0) < 2
                                        || surface != window.size()?)
                                {
                                    return Err(
                                        "incomplete playback or incorrect composition size".into(),
                                    );
                                }
                                if options.idle && index + 1 == files.len() {
                                    waiting = true;
                                    window.timer(FINISH, 5500)?;
                                }
                                // Keep draining through MPV_EVENT_NONE. Leaving the queue
                                // armed here suppresses the wakeup for the next file.
                            }
                            Event::Shutdown => return Err("unexpected libmpv shutdown".into()),
                            Event::Loaded => {
                                eprintln!("event=loaded elapsed_ms={}", start.elapsed().as_millis())
                            }
                        }
                    }
                    if active && !waiting && transport.state == State::Ended {
                        if index + 1 < files.len() {
                            index += 1;
                            continue 'playlist;
                        }
                        if interactive {
                            active = false;
                            continue 'playlist;
                        }
                        break 'playlist;
                    }
                    if waiting {
                        // Preserve the Phase 3 measurement hold. No interactive replay screen
                        // or fresh UI device allocation after EOF for this test-only path.
                        front.ui.stage = Stage::Loading;
                        front.ui.dismiss();
                        front.suppress(&window);
                    }
                    if dirty && !waiting && !awaiting_start {
                        front.sync(&transport, player);
                    }
                }
                RESIZE => {
                    window.refresh_icons();
                    dirty = true;
                    let new = window.size()?;
                    if new.0 != 0 && new.1 != 0 && new != size {
                        if let Err(error) = player.resize(new) {
                            eprintln!("event=resize_failed error={error:?}");
                            rebuild = true;
                        }
                        size = new;
                    }
                    rebuild |= session.check().is_err();
                }
                DISPLAY => {
                    if msg.wParam.0 != 0 {
                        front.ui.policy =
                            shell::preferences(front.ui.policy.battery, front.ui.policy.no_blur);
                        dirty = true
                    }
                    let current = display::monitor(window.hwnd);
                    if current != monitor || msg.wParam.0 != 0 {
                        monitor = current;
                        let next = display::query(monitor);
                        rebuild = next != output;
                        output = next;
                        if rebuild {
                            transport.reset = false
                        }
                    }
                }
                WM_TIMER if msg.wParam.0 == FINISH && waiting => {
                    profile.record("idle");
                    break 'playlist;
                }
                WM_TIMER if msg.wParam.0 == SAMPLE && options.diagnostics => {
                    profile.record(if waiting { "retained" } else { "sample" });
                    if !waiting {
                        player.sample();
                        eprintln!(
                            "event=presentation elapsed_ms={} count={:?}",
                            start.elapsed().as_millis(),
                            session.view.presents().ok()
                        );
                        rebuild = session.check().is_err();
                    }
                }
                _ => {
                    // SAFETY: dispatch the unchanged message on its receiving thread.
                    unsafe {
                        let _ = TranslateMessage(&msg);
                        DispatchMessageW(&msg);
                    }
                }
            }
            if dirty && !rebuild {
                front.paint(&window, &mut session)?;
                if options.diagnostics && msg.message == WAKE && !waiting {
                    front.report()
                }
            }
            if rebuild && !active {
                front.reset_view();
                drop(session);
                session = Session::new(&window, &settings, output, &profile)?;
                front.paint(&window, &mut session)?;
            } else if rebuild && !waiting {
                if transport.reset {
                    return Err("presentation failed again after session recovery".into());
                }
                transport.reset = true;
                transport.restore.get_or_insert((
                    session.player.position().unwrap_or(0.),
                    transport.state == State::Paused,
                ));
                transport.state = State::Loading;
                eprintln!("event=rebuild output={output:?}");
                front.reset_view();
                drop(session);
                session = Session::new(&window, &settings, output, &profile)?;
                initial = session.view.presents().ok();
                session.player.send(Command::Pause(true))?;
                session.player.send(Command::Speed(transport.speed))?;
                session.player.send(Command::Volume(transport.volume))?;
                session.player.mute(front.ui.muted)?;
                session.player.repeat_section(front.ui.section.active())?;
                session.player.open(&files[index])?;
                front.paint(&window, &mut session)?;
            }
        }
    }
    drop(front);
    drop(session.view);
    profile.record("detached");
    drop(session.player);
    profile.record("destroyed");
    if options.memory && options.idle {
        memory::settle(&window, &profile)?;
    }
    Ok(())
}

fn smoke_controls(
    window: &Window,
    fullscreen: &mut Option<WINDOWPLACEMENT>,
    player: &mut Player,
    t: &mut Transport,
) -> Result<()> {
    player.send(Command::Pause(true))?;
    player.send(Command::Volume(35))?;
    t.volume = 35;
    player.send(Command::Speed(125))?;
    if !player.paused() || player.volume() != Some(35.0) || player.speed() != Some(1.25) {
        return Err("pause/volume/speed readback failed".into());
    }
    player.send(Command::Speed(100))?;
    window.toggle(fullscreen)?;
    window.toggle(fullscreen)?;
    window.resize_test()?;
    let from = player.position().ok_or("no initial position")?;
    t.seek = Some((Instant::now(), from));
    player.send(Command::Seek(1))?;
    player.send(Command::Pause(false))?;
    if player.paused() || player.speed() != Some(1.) {
        return Err("resume failed".into());
    }
    Ok(())
}

fn notify(token: usize) {
    // SAFETY: only posts a value to our HWND. Callback is removed before destruction.
    unsafe {
        let _ = PostMessageW(Some(HWND(token as *mut _)), WAKE, WPARAM(0), LPARAM(0));
    }
}
