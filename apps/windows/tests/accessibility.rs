//! Desktop-only smoke. Use the staged release and synthetic fixture in the local workspace.
use std::{
    path::Path,
    process::{Child, Command, Stdio},
    thread::sleep,
    time::{Duration, Instant},
};
use windows::Win32::{
    Foundation::*,
    System::Com::*,
    UI::{Accessibility::*, WindowsAndMessaging::*},
};
use windows::core::{Result, w};
struct Player(Child);
impl Drop for Player {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
#[test]
#[ignore = "requires an interactive Windows desktop, staged DLL and avc.mkv"]
fn accessible_transport() -> Result<()> {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target");
    let mut player = Player(
        Command::new(base.join("x86_64-pc-windows-msvc/release/minframe.exe"))
            .env(
                "LOCALAPPDATA",
                base.canonicalize().unwrap().join("uia-test"),
            )
            .arg(base.join("media/avc.mkv"))
            .stderr(Stdio::inherit())
            .spawn()
            .unwrap(),
    );
    // SAFETY: this test thread owns COM and sends messages only to our child.
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
        let automation: IUIAutomation =
            CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)?;
        let start = Instant::now();
        let mut handle = None;
        let hwnd = loop {
            if let Ok(h) = FindWindowExW(None, handle, w!("MinFrame.Window"), None) {
                let mut pid = 0;
                GetWindowThreadProcessId(h, Some(&mut pid));
                if pid == player.0.id() {
                    break h;
                }
                handle = Some(h)
            } else {
                handle = None;
                sleep(Duration::from_millis(40))
            }
            assert!(start.elapsed() < Duration::from_secs(5));
        };
        sleep(Duration::from_millis(1500));
        let root = automation.ElementFromHandle(hwnd)?;
        let walker = automation.ControlViewWalker()?;
        let mut node = walker.GetFirstChildElement(&root)?;
        let mut pause = false;
        let mut seek = false;
        for _ in 0..32 {
            let label = node.CurrentName()?.to_string();
            println!("control={label}");
            if label == "Pause" {
                let pattern: IUIAutomationInvokePattern =
                    node.GetCurrentPatternAs(UIA_InvokePatternId)?;
                pattern.Invoke()?;
                pause = true;
                sleep(Duration::from_millis(250));
                assert_eq!(node.CurrentName()?.to_string(), "Play");
            }
            if label == "Seek" {
                let range: IUIAutomationRangeValuePattern =
                    node.GetCurrentPatternAs(UIA_RangeValuePatternId)?;
                assert!(range.CurrentValue()? < 100.);
                range.SetValue(40.)?;
                seek = true;
            }
            if pause && seek {
                break;
            }
            let Ok(next) = walker.GetNextSiblingElement(&node) else {
                break;
            };
            node = next;
        }
        PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0))?;
        assert!(player.0.wait().unwrap().success());
        drop((node, walker, root, automation));
        CoUninitialize();
        assert!(pause && seek)
    }
    Ok(())
}
