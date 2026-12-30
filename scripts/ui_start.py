"""Windows desktop regression for the empty window, Explorer and local drops."""
import ctypes as c
from ctypes import wintypes as w
import os
from pathlib import Path
import shutil
import struct
import subprocess
import tempfile
import time

from ui_dialogs import BENCH, BIN, OUT, owned_controls, owned_window, pick, ui, wait_for

ui.GetWindowTextW.argtypes = [w.HWND, w.LPWSTR, c.c_int]


def drop(hwnd, path):
    # WM_DROPFILES transfers a DROPFILES header and double-terminated UTF-16 list.
    kernel = c.WinDLL("kernel32", winmode=0x800)
    kernel.GlobalAlloc.argtypes = [w.UINT, c.c_size_t]
    kernel.GlobalAlloc.restype = w.HGLOBAL
    kernel.GlobalLock.argtypes = [w.HGLOBAL]
    kernel.GlobalLock.restype = c.c_void_p
    kernel.GlobalUnlock.argtypes = [w.HGLOBAL]
    kernel.GlobalFree.argtypes = [w.HGLOBAL]
    data = struct.pack("<IiiII", 20, 80, 100, 0, 1) + (str(path) + "\0\0").encode("utf-16le")
    handle = kernel.GlobalAlloc(2, len(data))
    if not handle:
        raise c.WinError()
    memory = kernel.GlobalLock(handle)
    if memory:
        c.memmove(memory, data, len(data))
        kernel.GlobalUnlock(handle)
    if not memory or not ui.PostMessageW(hwnd, 0x233, handle, 0):
        kernel.GlobalFree(handle)
        raise c.WinError()


def folder_button(proc):
    for _ in range(75):
        time.sleep(.08)
        for dialog in owned_controls(proc, None, "#32770"):
            for button in owned_controls(proc, dialog, "Button"):
                text = c.create_unicode_buffer(100)
                ui.GetWindowTextW(button, text, len(text))
                # Reopening the same path can leave the folder selected.
                if text.value in ("Open current folder", "Open selected folder"):
                    return button
    raise RuntimeError("Missing folder button in test picker")


def check(mode, root, clip):
    log = root / f"{mode}.log"
    env = {**os.environ, "LOCALAPPDATA": str(root)}
    with log.open("wb") as output, subprocess.Popen(
        [BIN, "--diagnostics"], stderr=output, env=env
    ) as proc:
        try:
            wait_for(proc, log, "stage=Idle")
            hwnd = owned_window(proc)

            def click(x, y):
                for message in (0x201, 0x202):
                    if not ui.PostMessageW(hwnd, message, int(message == 0x201), (y << 16) | x):
                        raise c.WinError()

            if mode == "retry":
                empty = root / "empty"
                empty.mkdir()
                drop(hwnd, empty)
                wait_for(proc, log, "event=selection_error")
                for _ in range(75):
                    time.sleep(.08)
                    dialogs = owned_controls(proc, None, "#32770")
                    if len(dialogs) == 1:
                        if not ui.PostMessageW(dialogs[0], 0x10, 0, 0):
                            raise c.WinError()
                        break
                else:
                    raise RuntimeError("Missing empty folder warning")
                for _ in range(75):
                    time.sleep(.08)
                    if not owned_controls(proc, None, "#32770"):
                        break
                else:
                    raise RuntimeError("Empty folder warning stayed open")
                click(60, 220)
                pick(proc, clip)
            elif mode.startswith("drop"):
                drop(hwnd, clip if mode == "drop-file" else clip.parent)
            else:
                click(60, 220)
                if mode == "file":
                    folder_button(proc)
                    dialog, = owned_controls(proc, None, "#32770")
                    if not ui.PostMessageW(dialog, 0x111, 2, 0):
                        raise c.WinError()
                    wait_for(proc, log, "event=action id=Open")
                    assert "stage=Loading" not in log.read_text(encoding="utf8")
                    click(548, 315)
                    pick(proc, clip)
                else:
                    pick(proc, clip.parent)
                    time.sleep(.6)
                    button = folder_button(proc)
                    if not ui.PostMessageW(button, 0xf5, 0, 0):
                        raise c.WinError()
            wait_for(proc, log, "stage=Playing")
            events = log.read_text(encoding="utf8")
            assert 'key="filename" value=Some("clip.mkv")' in events
            assert events.index("stage=Loading") < events.index("event=restart") < events.index("stage=Playing")
            assert "ripple_fallback" not in events and "overlay_retry" not in events
            ui.PostMessageW(hwnd, 0x10, 0, 0)
            assert proc.wait(timeout=10) == 0
            print(mode, "OK", flush=True)
        finally:
            if proc.poll() is None:
                proc.kill()


if __name__ == "__main__":
    BENCH.mkdir(exist_ok=True, parents=True)
    with tempfile.TemporaryDirectory(dir=BENCH) as temp:
        root = Path(temp)
        clip = root / "test media" / "clip.mkv"
        clip.parent.mkdir()
        shutil.copyfile(OUT / "avc.mkv", clip)
        for mode in ("drop-file", "drop-folder", "file", "folder", "retry"):
            check(mode, root, clip)
