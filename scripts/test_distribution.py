"""Disposable per-user test. Run on an empty profile. No global input or settings."""
import argparse
from contextlib import contextmanager
import ctypes as c
from ctypes import wintypes as w
import hashlib
import json
import mmap
import os
from pathlib import Path
import struct
import subprocess
import tempfile
import time
import winreg
import zipfile
from unittest.mock import patch
from package_windows import NAME, TARGET, VERSION, digest, pe

DIST = TARGET / "dist"
SETUP = DIST / f"{NAME}-setup.exe"
PORTABLE = DIST / f"{NAME}-portable.zip"
KEY = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\DDRMin.MinFrame"
SHELL = r"Software\Classes\SystemFileAssociations\.mp4\shell\DDRMin.MinFrame"
PROG = r"Software\Classes\DDRMin.MinFrame.Media"
ui = c.WinDLL("user32", winmode=0x800)
ui.IsWindowEnabled.argtypes = [w.HWND]
ui.GetDlgItem.restype = w.HWND
ui.GetDlgItem.argtypes = [w.HWND, c.c_int]
ui.PostMessageW.argtypes = [w.HWND, w.UINT, w.WPARAM, w.LPARAM]
ui.GetWindowThreadProcessId.argtypes = [w.HWND, c.POINTER(w.DWORD)]
ui.GetWindowTextW.argtypes = [w.HWND, w.LPWSTR, c.c_int]
ui.GetClassNameW.argtypes = [w.HWND, w.LPWSTR, c.c_int]
ui.GetClientRect.argtypes = [w.HWND, c.POINTER(w.RECT)]
ui.SetProcessDpiAwarenessContext(c.c_void_p(-4))


def require(ok, message):
    if not ok:
        raise RuntimeError(message)


def value(key, field=""):
    try:
        with winreg.OpenKey(winreg.HKEY_CURRENT_USER, key) as k:
            return winreg.QueryValueEx(k, field)[0]
    except FileNotFoundError:
        return None


def shell_folder(csidl):
    buf = c.create_unicode_buffer(1024)
    require(c.WinDLL("shell32", winmode=0x800).SHGetFolderPathW(None, csidl, None, 0, buf) == 0,
            "Cannot resolve shell folders")
    return Path(buf.value)


def clean():
    try:
        with winreg.OpenKey(winreg.HKEY_LOCAL_MACHINE, KEY):
            raise RuntimeError("Existing all-users installation")
    except FileNotFoundError:
        pass
    for folder in (2, 16):
        require(not (shell_folder(folder) / "MinFrame.lnk").exists(), "Existing MinFrame link")
    for key, field in [(KEY, "InstallLocation"), (PROG, ""), (SHELL, ""),
                       (r"Software\RegisteredApplications", "MinFrame")]:
        require(value(key, field) is None, f"Existing MinFrame registration {key}")


def window(proc, cls="MinFrame.Setup", title=None):
    found = []

    @c.WINFUNCTYPE(w.BOOL, w.HWND, w.LPARAM)
    def check(hwnd, unused):
        pid = w.DWORD()
        ui.GetWindowThreadProcessId(hwnd, c.byref(pid))
        name = c.create_unicode_buffer(96)
        ui.GetClassNameW(hwnd, name, 96)
        if pid.value == proc.pid and name.value == cls and (title is None or caption(hwnd) == title):
            found.append(hwnd)
        return True

    for _ in range(600 if title else 200):
        ui.EnumWindows(check, 0)
        if found and proc.poll() is None:
            return found[0]
        if proc.poll() is not None:
            break
        time.sleep(.05)
    raise RuntimeError(f"No test window {cls} {title}, exit {proc.poll()}")


def capture(hwnd, name):
    # Print only our test HWND. No desktop or other applications.
    gdi = c.WinDLL("gdi32", winmode=0x800)
    ui.GetDC.restype = gdi.CreateCompatibleDC.restype = gdi.CreateCompatibleBitmap.restype = w.HANDLE
    ui.GetDC.argtypes = [w.HWND]
    ui.PrintWindow.argtypes = [w.HWND, w.HDC, w.UINT]
    gdi.CreateCompatibleDC.argtypes = [w.HDC]
    gdi.CreateCompatibleBitmap.argtypes = [w.HDC, c.c_int, c.c_int]
    gdi.SelectObject.argtypes = [w.HDC, w.HANDLE]
    gdi.GetBitmapBits.argtypes = [w.HANDLE, c.c_long, c.c_void_p]
    r = w.RECT()
    ui.GetClientRect(hwnd, c.byref(r))
    dc = ui.GetDC(hwnd)
    copy = gdi.CreateCompatibleDC(dc)
    bmp = gdi.CreateCompatibleBitmap(dc, r.right, r.bottom)
    gdi.SelectObject(copy, bmp)
    require(ui.PrintWindow(hwnd, copy, 3), "PrintWindow failed")
    buf = c.create_string_buffer(4*r.right*r.bottom)
    require(gdi.GetBitmapBits(bmp, len(buf), buf) == len(buf), "Capture failed")
    gdi.DeleteDC(w.HDC(copy))
    gdi.DeleteObject(w.HANDLE(bmp))
    ui.ReleaseDC(w.HWND(hwnd), w.HDC(dc))
    subprocess.run(["ffmpeg", "-loglevel", "error", "-y", "-f", "rawvideo", "-pixel_format",
                    "bgr0", "-video_size", f"{r.right}x{r.bottom}", "-i", "-", "-frames:v", "1",
                    TARGET / f"installer-{name}.png"], input=buf.raw, check=True, timeout=8)


def click(h, number):
    require(ui.PostMessageW(ui.GetDlgItem(h, number), 0xf5, 0, 0), "BM_CLICK failed")


def run(exe, *args, expected=0):
    result = subprocess.run([exe, *args], timeout=75)
    require(result.returncode == expected, f"{exe.name} returned {result.returncode}, expected {expected}")


def check_icons(exe, icon):
    # RC stores each compressed PNG verbatim in the Windows resource section.
    kind, count = struct.unpack_from("<HH", icon, 2)
    require(kind == 1, "Invalid icon directory")
    sizes = set()
    with exe.open("rb") as stream, mmap.mmap(stream.fileno(), 0, access=mmap.ACCESS_READ) as image:
        for i in range(count):
            width, height, size, offset = struct.unpack_from("<BB6xII", icon, 6 + i * 16)
            png = icon[offset:offset + size]
            pixels = width or 256
            require(width == height and len(png) == size and
                    struct.unpack_from(">II", png, 16) == (pixels, pixels), "Incorrect icon dimensions")
            require(image.find(png) >= 0, f"{exe.name} is missing its {pixels}px icon")
            sizes.add(pixels)
    require({16, 20, 24, 28, 32, 40, 48, 56, 64, 80, 96, 112, 128, 192, 256} <= sizes,
            "Missing common shell or setup DPI sizes")


def wait_for_finish(h):
    text = c.create_unicode_buffer(48)
    for _ in range(300):
        ui.GetWindowTextW(ui.GetDlgItem(h, 14), text, len(text))
        if text.value == "Finish":
            time.sleep(.25)
            return
        time.sleep(.1)
    raise RuntimeError("Missing completion screen")


def desktop_remove(folder):
    with subprocess.Popen([folder / "Uninstall.exe"]) as proc:
        h = window(proc)
        try:
            time.sleep(.35)
            capture(h, "remove")
            click(h, 14)
            wait_for_finish(h)
            capture(h, "removed")
        finally:
            ui.PostMessageW(h, 0x10, 0, 0)
            require(proc.wait(timeout=12) == 0, "Interactive uninstall failed")


def desktop_install(folder):
    with subprocess.Popen([SETUP, "/S", "/PROGRESS", f"/D={folder}"]) as proc:
        hwnd = window(proc)
        time.sleep(.12)
        ui.PostMessageW(hwnd, 0x10, 0, 0)
        code = proc.wait(timeout=30)
        require(code == 1602 and not folder.exists(), f"Unsafe cancellation, exit {code}")
    clean()
    with subprocess.Popen([SETUP, "/DESKTOP", "/REGISTER", "/CONTEXT", f"/D={folder}"]) as proc:
        h = window(proc)
        try:
            time.sleep(.45)
            capture(h, "welcome")
            click(h, 12)
            time.sleep(.25)
            capture(h, "options")
            run(SETUP, "/S", expected=1618)
            click(h, 14)
            time.sleep(.38)
            capture(h, "progress")
            wait_for_finish(h)
            capture(h, "complete")
        finally:
            ui.PostMessageW(h, 0x10, 0, 0)
            require(proc.wait(timeout=12) == 0, "Interactive install did not complete")


def caption(hwnd):
    text = c.create_unicode_buffer(120)
    ui.GetWindowTextW(hwnd, text, len(text))
    return text.value


@contextmanager
def maintenance(exe=SETUP):
    proc = subprocess.Popen([exe])
    try:
        yield proc
    finally:
        # Close only windows belonging to this test host if an assertion failed.
        if proc.poll() is None:
            for _ in range(3):
                if proc.poll() is not None:
                    break

                @c.WINFUNCTYPE(w.BOOL, w.HWND, w.LPARAM)
                def close(hwnd, unused):
                    pid = w.DWORD()
                    ui.GetWindowThreadProcessId(hwnd, c.byref(pid))
                    if pid.value == proc.pid:
                        ui.PostMessageW(hwnd, 0x10, 0, 0)
                    return True

                ui.EnumWindows(close, 0)
                time.sleep(.3)
            proc.wait(timeout=35)


def prompt(proc, title, action, screenshot=None):
    dialog = window(proc, "MinFrame.Setup.Prompt", title)
    time.sleep(.25)
    require(caption(ui.GetDlgItem(dialog, 14)) == action, "Wrong prompt action")
    if screenshot:
        capture(dialog, screenshot)
    return dialog


def begin_change(proc, action, running=False):
    h = window(proc)
    time.sleep(.25)
    require(caption(ui.GetDlgItem(h, 14)) == action, "Incorrect maintenance action")
    click(h, 14)
    if action != "Uninstall" and not running:
        dialog = prompt(proc, f"{action} MinFrame?", action, action.lower())
        require(not ui.IsWindowEnabled(h), "Prompt is not modal")
        click(dialog, 14)
    return h


def finish_change(proc, h):
    wait_for_finish(h)
    ui.PostMessageW(h, 0x10, 0, 0)
    require(proc.wait(timeout=12) == 0, "Maintenance failed")


def desktop_update(folder):
    old = value(KEY, "DisplayVersion")
    original = digest(folder / "minframe.exe")
    with maintenance() as proc:
        h = window(proc)
        time.sleep(.25)
        click(h, 14)
        dialog = prompt(proc, "Update MinFrame?", "Update")
        click(dialog, 15)
        time.sleep(.3)
        require(ui.IsWindowEnabled(h), "Back failed to return to setup")
        ui.PostMessageW(h, 0x10, 0, 0)
        require(proc.wait(timeout=10) == 1602, "Update cancellation failed")
    require(value(KEY, "DisplayVersion") == old and digest(folder / "minframe.exe") == original,
            "Cancelled update changed installed version")
    env = dict(os.environ, LOCALAPPDATA=str(folder.parent / "old-profile"))
    with subprocess.Popen([folder / "minframe.exe"], env=env) as player:
        installed = window(player, "MinFrame.Window")
        try:
            with maintenance() as proc:
                h = begin_change(proc, "Update", running=True)
                dialog = window(proc, "MinFrame.Setup.Prompt")
                require(caption(dialog) in ("Close MinFrame?", "Save and close MinFrame?"),
                        "Missing preflight confirmation")
                require(player.poll() is None, "Update closed the player before confirmation")
                click(dialog, 14)
                finish_change(proc, h)
            require(player.wait(timeout=5) == 0, "Old player failed to close")
        finally:
            if player.poll() is None:
                ui.PostMessageW(installed, 0x10, 0, 0)
    require(value(KEY, "Options") == "1111", "Update changed integration choices")


def desktop_conflicts(folder):
    # Simulate a future and a damaged version only on this disposable registration.
    require(value(KEY, "InstallLocation") == str(folder) and value(KEY, "DisplayVersion") == VERSION,
            "Unexpected installation")
    original = digest(folder / "minframe.exe")
    with winreg.OpenKey(winreg.HKEY_CURRENT_USER, KEY, 0, winreg.KEY_SET_VALUE) as key:
        try:
            for version, title, name in [("99.0.0", "A newer version is installed", "newer"),
                                         ("unknown", "Can't verify the version", "unknown")]:
                winreg.SetValueEx(key, "DisplayVersion", 0, winreg.REG_SZ, version)
                run(SETUP, "/S", expected=1638)
                with maintenance() as proc:
                    click(prompt(proc, title, "Close", name), 14)
                    require(proc.wait(timeout=10) == 1638, "Unsafe replacement")
                require(value(KEY, "DisplayVersion") == version and digest(folder / "minframe.exe") == original,
                        "Blocked update changed installed version")
        finally:
            winreg.SetValueEx(key, "DisplayVersion", 0, winreg.REG_SZ, VERSION)
    with maintenance() as proc:
        with (folder / "libmpv-2.dll").open("rb"):
            h = begin_change(proc, "Repair")
            dialog = prompt(proc, "Files are still in use", "Try again", "locked")
        click(dialog, 14)
        finish_change(proc, h)


def desktop_running(folder, player, other):
    for exe, action in [(folder / "Uninstall.exe", "Uninstall"), (SETUP, "Repair")]:
        with maintenance(exe) as proc:
            begin_change(proc, action, running=True)
            if action == "Uninstall":
                dialog = prompt(proc, "MinFrame is running", "Close and continue", "running")
            else:
                dialog = prompt(proc, "Save and close MinFrame?", "Save and close", "resume")
            require(not Path(str(folder) + ".MinFrame-new").exists(), "Staged before consent")
            click(dialog, 15)
            require(proc.wait(timeout=30) == 1602, "Close refusal must cancel without an error")
        require(player.poll() is None and other.poll() is None, "Decline interrupted playback")
        require(folder.exists() and not Path(str(folder) + ".MinFrame-new").exists(),
                "Unexpected changes after declining close")
    with maintenance() as proc:
        h = begin_change(proc, "Repair", running=True)
        click(prompt(proc, "Save and close MinFrame?", "Save and close"), 14)
        finish_change(proc, h)
    require(player.wait(timeout=3) == 0 and other.poll() is None, "Wrong player closed")


def playback(folder, portable, work, clip):
    data = work / "profile"
    env = dict(os.environ, LOCALAPPDATA=str(data))
    data = data / "MinFrame"
    data.mkdir(parents=True)
    (data / "Presets").mkdir()
    sentinel = data / "Presets/keep.toml"
    sentinel.write_text("# user preference")
    for exe in [portable / "minframe.exe", folder / "minframe.exe"]:
        result = subprocess.run([exe, "--smoke", clip], env=env, capture_output=True, timeout=45)
        (TARGET / f"smoke-{exe.parent.name}.log").write_bytes(result.stderr)
        require(result.returncode == 0 and b"event=eof" in result.stderr, "Playback or redirected diagnostics failed")
    with subprocess.Popen([portable / "minframe.exe"], env=env) as other:
        try:
            window(other, "MinFrame.Window")
            with subprocess.Popen([folder / "minframe.exe"], env=env) as player:
                installed = window(player, "MinFrame.Window")
                try:
                    run(SETUP, "/S", expected=32)
                    require(player.poll() is None, "Unrequested close")
                    run(SETUP, "/S", "/PROGRESS", expected=32)
                    desktop_running(folder, player, other)
                finally:
                    if player.poll() is None:
                        ui.PostMessageW(installed, 0x10, 0, 0)
            with subprocess.Popen([folder / "minframe.exe"], env=env) as player:
                installed = window(player, "MinFrame.Window")
                try:
                    run(SETUP, "/S", "/CLOSE")
                    require(player.wait(timeout=3) == 0, "Graceful close failed")
                    require(other.poll() is None, "Portable instance affected")
                finally:
                    if player.poll() is None:
                        ui.PostMessageW(installed, 0x10, 0, 0)
        finally:
            if other.poll() is None:
                ui.PostMessageW(window(other, "MinFrame.Window"), 0x10, 0, 0)
                other.wait(timeout=15)
    require((portable / "Data/placement.txt").exists() and (data / "placement.txt").exists(),
            "Missing isolated placement")
    require(sentinel.read_text() == "# user preference", "Preferences changed")
    dll = portable / "libmpv-2.dll"
    dll.rename(portable / "missing")
    for bad in (None, b"MZ"):
        if bad:
            dll.write_bytes(bad)
        result = subprocess.run([portable / "minframe.exe", "--smoke", clip], env=env, timeout=20)
        require(result.returncode != 0, "Invalid engine accepted")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--desktop", type=Path, help="Use a local audio/video clip and capture setup")
    parser.add_argument("--previous", type=Path, help="Reviewed previous installer")
    parser.add_argument("--release", action="store_true", help="Require the complete reviewed release set")
    args = parser.parse_args()
    expected = {SETUP.name, PORTABLE.name, f"{NAME}-source.zip", "inventory.json"}
    if args.release:
        from release_guard import approve, check_native_source
        approve()
        check_native_source(DIST / "libmpv-source.zip")
        require({p.name for p in DIST.iterdir()} == expected | {"libmpv-source.zip", "SHA256SUMS.txt"},
                "Unexpected release contents")
    if (DIST / "libmpv-source.zip").exists():
        expected.add("libmpv-source.zip")
    for line in (DIST / "SHA256SUMS.txt").read_text().splitlines():
        sha, name = line.split("  ")
        require(name in expected and digest(DIST / name) == sha, "Checksum mismatch")
        expected.remove(name)
    require(not expected, "Missing checksums")
    clean()
    pe(SETUP)
    with tempfile.TemporaryDirectory(dir=TARGET) as temp, patch.dict(os.environ, TEMP=temp, TMP=temp):
        work = Path(temp)
        folder = work / "MinFrame 视频"
        portable = work / "Portable 東京"
        with zipfile.ZipFile(PORTABLE) as z:
            z.extractall(portable)
        for file in ("minframe.exe", "libmpv-2.dll"):
            pe(portable / file)
        require((portable / "MinFrame.portable").is_file(), "Missing portable marker")
        documents = ("LICENSE", "LICENSES.zip", "ARTWORK.md", "THIRD_PARTY_NOTICES.md",
                     "LIBRARY-REPLACEMENT.md", "sdk-audit.json", "NOTICE.txt", "LICENSE.LGPL",
                     "Rust-licenses.txt", "NSIS-COPYING.txt", "build-details.md", "dependencies.json")
        with zipfile.ZipFile(portable / "LICENSES.zip") as notices:
            require(notices.testzip() is None, "Damaged notices")
            for name in ("LICENSES/CC0-1.0.txt", "LICENSES/LGPL-3.0.txt", "LICENSES/rust/inventory.json",
                         "rust-toolchain/COPYRIGHT-library.html"):
                require(bool(notices.read(name)), f"Missing {name}")
        with zipfile.ZipFile(DIST / f"{NAME}-source.zip") as source:
            require(source.testzip() is None, "Damaged sources")
            icon = source.read("MinFrame/apps/windows/minframe.ico")
            check_icons(SETUP, icon)
            check_icons(portable / "minframe.exe", icon)
            records = json.loads(source.read("MinFrame/LICENSES/rust/inventory.json"))
            require(records == json.loads((portable / "dependencies.json").read_bytes())["rust"],
                    "Rust inventory differs from the distributed sources")
            for record in records:
                crate = f"crates-io/{record['name']}-{record['version']}.crate"
                require(hashlib.sha256(source.read(crate)).hexdigest() == record["sha256"], "Wrong crate source")
            for name in ("LICENSE", "ARTWORK.md", "THIRD_PARTY_NOTICES.md"):
                require(source.read("MinFrame/" + name) == (portable / name).read_bytes(), "Notice mismatch")
        run(SETUP, "/S", "/D=relative", expected=87)
        run(SETUP, "/S", f"/D={portable}", expected=87)
        try:
            if args.previous:
                run(args.previous, "/S", "/DESKTOP", "/REGISTER", "/CONTEXT", f"/D={folder}")
                require(value(KEY, "DisplayVersion") != VERSION, "Not an older package")
                if args.desktop:
                    desktop_update(folder)
                else:
                    run(SETUP, "/S")
            elif args.desktop:
                desktop_install(folder)
            else:
                run(SETUP, "/S", "/DESKTOP", "/REGISTER", "/CONTEXT", f"/D={folder}")
            require(value(KEY, "InstallLocation") == str(folder), "Incorrect install location")
            require(value(KEY, "DisplayVersion") == VERSION, "Version mismatch")
            require(value(PROG + r"\shell\open\command") == f'"{folder}\\minframe.exe" -- "%1"', "Bad command")
            require(value(SHELL) == "Play with MinFrame", "Missing context menu")
            for csidl in (2, 16):
                require((shell_folder(csidl) / "MinFrame.lnk").is_file(), "Missing shortcut")
            for file in ("minframe.exe", "libmpv-2.dll", *documents):
                require(digest(folder / file) == digest(portable / file), "Binary mismatch")
            pe(folder / "Uninstall.exe")
            check_icons(folder / "Uninstall.exe", icon)
            unexpected = folder / "user.txt"
            unexpected.write_text("preserve")
            run(SETUP, "/S", expected=87)
            require(unexpected.read_text() == "preserve", "Unexpected file removed")
            unexpected.unlink()
            # Simulate interruption after the old directory has been moved aside.
            folder.rename(Path(str(folder) + ".MinFrame-previous"))
            run(SETUP, "/S", f"/LOG={work / 'repair.log'}")
            require("Ok(())" in (work / "repair.log").read_text(encoding="utf8"), "Missing log")
            if args.desktop:
                run(SETUP, "/S", "/PROGRESS")
                desktop_conflicts(folder)
                playback(folder, portable, work, args.desktop.resolve())
        finally:
            if value(KEY, "InstallLocation") == str(folder):
                run(folder / "Uninstall.exe", "/S")
            retired = Path(str(folder) + ".MinFrame-previous")
            for _ in range(120):
                if not retired.exists():
                    break
                time.sleep(.1)
            clean()
            require(not folder.exists() and not retired.exists(), "Uninstall incomplete")
        if args.desktop:
            require((work / "profile/MinFrame/Presets/keep.toml").read_text() == "# user preference",
                    "Preferences removed")
        run(SETUP, "/S", "/NOSTARTMENU", f"/D={folder}")
        try:
            require(not (shell_folder(2) / "MinFrame.lnk").exists(), "Unexpected Start shortcut")
            run(SETUP, "/S")
            require(not (shell_folder(2) / "MinFrame.lnk").exists(), "Repair changed Start choice")
            require(not (shell_folder(16) / "MinFrame.lnk").exists(), "Unexpected desktop shortcut")
            require(value(SHELL) is None and value(PROG) is None, "Unexpected media registrations")
        finally:
            if args.desktop:
                desktop_remove(folder)
            else:
                run(folder / "Uninstall.exe", "/S")
            for _ in range(120):
                if not retired.exists():
                    break
                time.sleep(.1)
            clean()
            require(not retired.exists(), "Maintenance host still present")
    print("Distribution checks passed")


if __name__ == "__main__":
    main()
