//! Win32 dispatcher. The window procedure never borrows the running session,
//! even when Windows re-enters it during a synchronous resize.
mod window;
use mpv_backend::Player;
use player_core::{Command, Event, Media, Playback, Settings, State};
use window::{Composition, RESIZE, WAKE, Window};
use windows::{
    Win32::{Foundation::*, UI::WindowsAndMessaging::*},
    core::Error,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub(super) fn run(media: Media, settings: Settings, smoke: bool) -> Result<()> {
    let start = std::time::Instant::now();
    let window = Window::new()?;
    let mut player = Player::new(settings, window.size()?, notify, window.hwnd.0 as usize)?;
    // Locals drop in reverse order, including all error paths.
    let composition = Composition::attach(&window, player.swap_chain()?)?;
    window.show();
    player.open(&media)?;
    let mut state = State::default();
    let mut seek_start = None;
    let mut seek_confirmed = false;
    let mut fullscreen = None;
    let mut size = window.size()?;
    let initial = if smoke {
        eprintln!(
            "event=cpu avx2={} avx512f={}",
            is_x86_feature_detected!("avx2"),
            is_x86_feature_detected!("avx512f")
        );
        composition.presents()?
    } else {
        0
    };
    loop {
        let mut msg = MSG::default();
        // SAFETY: live MSG storage on the owning thread, no message filters.
        match unsafe { GetMessageW(&mut msg, None, 0, 0) }.0 {
            -1 => return Err(Error::from_thread().into()),
            0 => break,
            _ => (),
        }
        match msg.message {
            WAKE => {
                while let Some(event) = player.next_event()? {
                    state.update(&event);
                    match event {
                        Event::Restart => {
                            composition.check(player.swap_chain()?)?;
                            eprintln!(
                                "event=restart hwdec={:?} ao={:?} position={:?} elapsed_ms={}",
                                player.decoder(),
                                player.audio_output(),
                                player.position(),
                                start.elapsed().as_millis()
                            );
                            if smoke && seek_start.is_none() {
                                player.send(Command::Pause(true))?;
                                seek_start = Some(player.position().ok_or("no initial position")?);
                                player.send(Command::Volume(35))?;
                                if !player.paused() || player.volume() != Some(35.0) {
                                    return Err("pause/volume readback failed".into());
                                }
                                window.toggle(&mut fullscreen)?;
                                window.toggle(&mut fullscreen)?;
                                window.resize_test()?;
                                player.send(Command::Seek(1))?;
                                player.send(Command::Pause(false))?;
                                if player.paused() {
                                    return Err("resume failed".into());
                                }
                            } else if let Some(start) = seek_start {
                                seek_confirmed |=
                                    player.position().is_some_and(|pos| pos >= start + 0.8);
                            }
                        }
                        Event::VideoChanged => composition.check(player.swap_chain()?)?,
                        Event::End => {
                            if !smoke {
                                return Ok(());
                            }
                            let count = composition.presents()?.wrapping_sub(initial);
                            let surface = composition.size()?;
                            eprintln!("event=eof presents={count} surface={surface:?}");
                            if !seek_confirmed || count < 2 || surface != window.size()? {
                                return Err(
                                    "incomplete playback or incorrect composition size".into()
                                );
                            }
                            return Ok(());
                        }
                        Event::Shutdown => return Err("unexpected libmpv shutdown".into()),
                        Event::Loaded => eprintln!("event=loaded"),
                    }
                }
            }
            RESIZE => {
                let new = window.size()?;
                if new.0 != 0 && new.1 != 0 && new != size {
                    player.resize(new)?;
                    size = new;
                }
                composition.check(player.swap_chain()?)?;
            }
            WM_KEYDOWN => {
                let repeat = msg.lParam.0 & (1 << 30) != 0;
                let command = match msg.wParam.0 {
                    0x1b if fullscreen.is_none() => break,
                    0x46 | 0x7a | 0x1b if !repeat => {
                        window.toggle(&mut fullscreen)?;
                        continue;
                    }
                    0x20 if !repeat && matches!(state, State::Playing | State::Paused) => {
                        Command::Pause(state != State::Paused)
                    }
                    0x25 => Command::Seek(-5),
                    0x27 => Command::Seek(5),
                    key @ (0x26 | 0x28) => {
                        let delta = if key == 0x26 { 5.0 } else { -5.0 };
                        Command::Volume(
                            (player.volume().unwrap_or(100.0) + delta).clamp(0.0, 100.0) as u8,
                        )
                    }
                    _ => continue,
                };
                match player.send(command) {
                    Ok(()) => {
                        if let Command::Pause(value) = command {
                            state.paused(value)
                        }
                    }
                    Err(e) => eprintln!("level=warn command={command:?} error={e:?}"),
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
    }
    if smoke {
        return Err("smoke interrupted before EOF".into());
    }
    Ok(())
}

fn notify(token: usize) {
    // SAFETY: only posts a value to our HWND. Callback is removed before destruction.
    unsafe {
        let _ = PostMessageW(Some(HWND(token as *mut _)), WAKE, WPARAM(0), LPARAM(0));
    }
}
