//! Opt-in process snapshots. All memory counters are bytes.
use super::{FINISH, Result, Window};
use std::time::Instant;
use windows::{
    Win32::{
        System::{ProcessStatus::*, Threading::*},
        UI::WindowsAndMessaging::*,
    },
    core::Error,
};

pub(super) struct Profiler(pub Option<Instant>);

impl Profiler {
    pub fn record(&self, stage: &str) {
        let Some(start) = self.0 else { return };
        let mut counters = PROCESS_MEMORY_COUNTERS_EX2::default();
        let mut handles = 0;
        // SAFETY: current process pseudo-handle, live repr(C) storage and the
        // exact size of the extended counters. Older OS builds may reject EX2.
        unsafe {
            let process = GetCurrentProcess();
            if !K32GetProcessMemoryInfo(
                process,
                std::ptr::from_mut(&mut counters).cast(),
                size_of_val(&counters) as u32,
            )
            .as_bool()
                || GetProcessHandleCount(process, &mut handles).is_err()
            {
                eprintln!("event=memory_unavailable stage={stage}");
                return;
            }
        }
        eprintln!(
            "event=memory stage={stage} ms={} ws={} private_ws={} private_bytes={} commit={} shared_commit={} handles={handles}",
            start.elapsed().as_millis(),
            counters.WorkingSetSize,
            counters.PrivateWorkingSetSize,
            counters.PrivateUsage,
            counters.PagefileUsage,
            counters.SharedCommitUsage
        );
    }
}

// Allow deferred driver and compositor cleanup with the HWND and apartment
// still alive. No access to the destroyed session, including on a late wake.
pub(super) fn settle(window: &Window, profile: &Profiler) -> Result<()> {
    window.timer(FINISH, 3000)?;
    let mut msg = MSG::default();
    loop {
        // SAFETY: owned message buffer, dispatch unchanged messages on the UI thread.
        unsafe {
            match GetMessageW(&mut msg, None, 0, 0).0 {
                -1 => return Err(Error::from_thread().into()),
                0 => return Ok(()),
                _ => (),
            }
            if msg.hwnd == window.hwnd && msg.message == WM_TIMER && msg.wParam.0 == FINISH {
                profile.record("settled");
                return Ok(());
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
