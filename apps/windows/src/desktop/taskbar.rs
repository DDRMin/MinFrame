//! Explorer owns presentation. Keep the COM proxy on the window's STA and
//! publish only changed values, including while the transport is hidden.
use super::window::{Icon, PAUSE_ICON, PLAY_ICON};
use player_core::ui::{Stage, Ui};
use windows::{
    Win32::{
        Foundation::HWND,
        System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance},
        UI::{
            HiDpi::GetSystemMetricsForDpi,
            Shell::{ITaskbarList3, TBPF_NOPROGRESS, TBPF_NORMAL, TBPF_PAUSED, TaskbarList},
            WindowsAndMessaging::{HICON, SM_CXSMICON},
        },
    },
    core::{Result, w},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Status {
    paused: Option<bool>,
    percent: Option<u64>,
}

impl Status {
    fn from_ui(u: &Ui) -> Self {
        if !u.playing() {
            return Self::default();
        }
        let pos = u.details.seek_target.unwrap_or(u.details.position);
        let duration = u.details.duration;
        Self {
            paused: Some(u.stage == Stage::Paused),
            percent: (pos.is_finite() && duration.is_finite() && duration > 0.)
                .then(|| (pos / duration * 100.).clamp(0., 100.) as u64),
        }
    }
}

#[derive(Default)]
pub(super) struct Taskbar {
    list: Option<ITaskbarList3>,
    sent: Option<(Status, u32)>,
}

impl Taskbar {
    pub fn connect(&mut self) {
        self.sent = None;
        // SAFETY: called after TaskbarButtonCreated on the initialized UI STA.
        // Reacquire the interface if Explorer recreated the button.
        let result = unsafe {
            CoCreateInstance(&TaskbarList, None, CLSCTX_INPROC_SERVER)
                .and_then(|list: ITaskbarList3| list.HrInit().map(|_| list))
        };
        self.list = result
            .inspect_err(|e| eprintln!("event=taskbar_unavailable error={e:?}"))
            .ok();
    }

    pub fn hidden_interval(&self, u: &Ui) -> Option<u32> {
        let duration = u.details.duration;
        // Milliseconds per percentage point. Speed is stored in percent.
        (self.list.is_some() && u.stage == Stage::Playing && duration.is_finite() && duration > 0.)
            .then(|| {
                let rate = f64::from(u.speed.max(1)) / 100.;
                (duration * 10. / rate).clamp(300., 60_000.) as u32
            })
    }

    pub fn update(&mut self, hwnd: HWND, u: &Ui, dpi: u32, diagnostics: bool) {
        let Some(list) = &self.list else { return };
        let status = Status::from_ui(u);
        if self.sent == Some((status, dpi)) {
            return;
        }
        match publish(list, hwnd, self.sent, status, dpi) {
            Ok(()) => {
                self.sent = Some((status, dpi));
                if diagnostics {
                    eprintln!(
                        "event=taskbar stage={:?} percent={:?} dpi={dpi}",
                        u.stage, status.percent
                    );
                }
            }
            Err(error) => {
                eprintln!("event=taskbar_unavailable error={error:?}");
                self.list = None;
            }
        }
    }
}

fn publish(
    list: &ITaskbarList3,
    hwnd: HWND,
    previous: Option<(Status, u32)>,
    status: Status,
    dpi: u32,
) -> Result<()> {
    // SAFETY: HWND and proxy are live on this STA. Explorer copies the
    // overlay before returning. Labels are static and no pointers escape.
    unsafe {
        let changed =
            previous.is_none_or(|(old, old_dpi)| old.paused != status.paused || dpi != old_dpi);
        if changed {
            if let Some(paused) = status.paused {
                let (resource, label) = if paused {
                    (PAUSE_ICON, w!("Paused"))
                } else {
                    (PLAY_ICON, w!("Playing"))
                };
                let icon = Icon::load(resource, GetSystemMetricsForDpi(SM_CXSMICON, dpi))?;
                list.SetOverlayIcon(hwnd, icon.0, label)?;
            } else {
                list.SetOverlayIcon(hwnd, HICON::default(), w!(""))?;
            }
        }
        if let Some(value) = status.percent {
            list.SetProgressValue(hwnd, value, 100)?;
            if changed || status.paused == Some(true) {
                list.SetProgressState(
                    hwnd,
                    if status.paused == Some(true) {
                        TBPF_PAUSED
                    } else {
                        TBPF_NORMAL
                    },
                )?;
            }
        } else {
            list.SetProgressState(hwnd, TBPF_NOPROGRESS)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use player_core::ui::{Appearance, Policy};

    #[test]
    fn status_follows_playback_including_paused_seeks_and_cleanup() {
        let mut ui = Ui::new(Appearance::fresh(), Policy::default());
        ui.stage = Stage::Playing;
        ui.details.duration = 120.;
        ui.details.position = 75.;
        let status = Status::from_ui(&ui);
        assert_eq!(status.paused, Some(false));
        assert_eq!(status.percent, Some(62));
        ui.stage = Stage::Paused;
        ui.details.position = 60.;
        let status = Status::from_ui(&ui);
        assert_eq!(status.paused, Some(true));
        assert_eq!(status.percent, Some(50));
        ui.details.seek_target = Some(30.);
        assert_eq!(Status::from_ui(&ui).percent, Some(25));
        ui.details.seek_target = None;
        ui.details.position = 130.;
        assert_eq!(Status::from_ui(&ui).percent, Some(100));
        for duration in [0., -1., f64::INFINITY, f64::NAN] {
            ui.details.duration = duration;
            assert_eq!(Status::from_ui(&ui).percent, None);
        }
        ui.details.duration = 120.;
        for stage in [Stage::Loading, Stage::Error, Stage::Idle, Stage::Ended] {
            ui.stage = stage;
            assert_eq!(Status::from_ui(&ui), Status::default());
        }
    }
}
