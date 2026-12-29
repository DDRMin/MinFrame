"""Release-only desktop test. Use a disposable profile and our foreground HWND only."""
import ctypes as c
import time
import subprocess
import tomllib
from ctypes import wintypes as w
import ui_test as harness
from ui_capture import ui
from ui_dialogs import pick
from keys import wait_for

class Keyboard(c.Structure):
    _fields_ = [("vk", w.WORD), ("scan", w.WORD), ("flags", w.DWORD),
                ("time", w.DWORD), ("extra", c.c_size_t)]

class Payload(c.Union):
    _fields_ = [("key", Keyboard), ("padding", c.c_byte * 32)]

class Input(c.Structure):
    _fields_ = [("kind", w.DWORD), ("payload", Payload)]

ui.SendInput.argtypes = [w.UINT, c.POINTER(Input), c.c_int]

def focus(hwnd):
    if ui.GetForegroundWindow()==hwnd:
        return
    # Activate with a click only if the test caption is visible. Restore the cursor.
    pos=w.POINT(90,24)
    old=w.POINT()
    if not ui.ClientToScreen(hwnd,c.byref(pos)) or not ui.GetCursorPos(c.byref(old)):
        raise c.WinError()
    if ui.WindowFromPoint(pos)!=hwnd:
        raise RuntimeError("Test caption is obscured")
    try:
        if not ui.SetCursorPos(pos.x,pos.y):
            raise c.WinError()
        current=w.POINT()
        if ui.GetCursorPos(c.byref(current)) and ui.WindowFromPoint(current)==hwnd:
            ui.mouse_event(2,0,0,0,0)
            ui.mouse_event(4,0,0,0,0)
    finally:
        ui.SetCursorPos(old.x,old.y)
    time.sleep(.18)

def press(hwnd, *keys):
    if ui.GetForegroundWindow() != hwnd:
        raise RuntimeError("Test player lost foreground")
    events = [Input(1, Payload(key=Keyboard(v, 0, flag, 0, 0)))
              for flag, order in [(0, keys), (2, reversed(keys))] for v in order]
    count = len(events)
    if ui.SendInput(count, (Input * count)(*events), c.sizeof(Input)) != count:
        raise c.WinError()
    time.sleep(.09)

def main():
    harness.prefs.parent.mkdir(parents=True, exist_ok=True)
    # One indexed frame per second. Keep generated test media in ignored test storage.
    fixture=harness.base/"index.mp4"
    subprocess.run(["ffmpeg","-loglevel","error","-n","-f","lavfi","-i",
                    "testsrc2=size=640x360:rate=25","-t","8","-c:v","libx264",
                    "-g","25","-sc_threshold","0",fixture],check=True)
    with harness.launch("shortcuts-index",fixture,"chrome=1") as (log,key,post,size,shot):
        key(32)
        time.sleep(.4)
        focus(key.hwnd)
        press(key.hwnd,ord("G"))
        for v in (ord("2"),0xbe,ord("5"),13):
            press(key.hwnd,v)
        time.sleep(.5)
        for v in (39,37):
            press(key.hwnd,17,16,v)
            time.sleep(.5)
        indexed=log.read_text(encoding="utf8")
        assert "control_error" not in indexed
        assert "position=Some(3.0)" in indexed.split("id=Op(Keyframe(true))")[-1]
        assert "position=Some(2.0)" in indexed.split("id=Op(Keyframe(false))")[-1]
    path = harness.prefs.with_name("shortcuts.toml")
    with harness.launch("shortcuts", "avc", "layout=4\nmaterial=1\nchrome=1\nmotion=3") as (log,key,post,size,shot):
        def events():
            return log.read_text(encoding="utf8")
        def down(n):
            for _ in range(n):
                key(40)
            key(13)
            time.sleep(.25)
        time.sleep(.4)
        hwnd=key.hwnd
        focus(hwnd)
        press(hwnd,32)
        post(0x100,32,1<<30)
        size(1340,900)
        press(hwnd,0x74)
        down(7)
        assert "menu=Some(Category(Input))" in events()
        shot("shortcut-list")
        for ch in "MUTE":
            press(hwnd,ord(ch))
        assert "muted=true" not in events()
        down(5)
        down(2)
        assert "menu=Some(Record(" in events()
        press(hwnd,32)
        shot("shortcut-record")
        press(hwnd,13)
        shot("shortcut-conflict")
        assert "menu=Some(Conflict(" in events() and not path.exists()
        press(hwnd,27)
        down(2)
        press(hwnd,17,16,ord("P"))
        press(hwnd,13)
        key(27)
        time.sleep(.35)
        data=tomllib.loads(path.read_text(encoding="utf8"))
        assert data["custom"]["bindings"]["audio.toggle_mute"]==["Ctrl+Shift+P"]
        press(hwnd,ord("M"))
        assert "muted=true" not in events()
        press(hwnd,17,16,ord("P"))
        assert "muted=true" in events()
        assert events().count("id=Button(Play)")==1
        press(hwnd,13)
        time.sleep(.45)
        key(0x75)
        time.sleep(.25)
        assert "menu=Some(Playlist)" in events()
        key(27)
        key(27)
        time.sleep(.4)
        key(65)
        time.sleep(.3)
        key(27)
        key(9)
        time.sleep(.25)
        key(27)
        assert "menu=Some(Audio)" in events() and "menu=Some(Details)" in events()
        time.sleep(.2)
        press(hwnd,0xdb)
        press(hwnd,17,8)
        time.sleep(.5)
        press(hwnd,0xdd)
        assert "event=section active=Some" in events()
        press(hwnd,0xdc)
        press(hwnd,16,0xdb)
        press(hwnd,16,0xdd)
        for v in (70,68,67,90,90,90):
            press(hwnd,v)
        press(hwnd,18,72)
        press(hwnd,18,72)
        press(hwnd,16,0xbc)
        press(hwnd,16,0xbf)
        press(hwnd,17,16,39)
        time.sleep(.4)
        assert "id=Op(Keyframe(true))" in events()
        assert "id=Op(Visibility)" in events()
        assert "id=Op(Delay(false, 0))" in events()
        press(hwnd,ord("G"))
        press(hwnd,ord("2"))
        press(hwnd,13)
        time.sleep(.4)
        assert "position=Some(2." in events()
        # Add a wheel gesture, then clear only that gesture and persist a preset.
        press(hwnd,16,0x78)
        down(5)
        down(1)
        post(0x20a,120<<16,0)
        time.sleep(.2)
        key(13)
        time.sleep(.2)
        down(1)
        assert "WheelUp" in tomllib.loads(path.read_text(encoding="utf8"))["custom"]["bindings"]["audio.toggle_mute"]
        key(27)
        time.sleep(.2)
        post(0x20a,120<<16,0)
        time.sleep(.3)
        assert "muted=false" in events().split("id=Button(Mute)")[-1]
        press(hwnd,16,0x78)
        down(5)
        key(40)
        key(40)
        key(40)
        key(0x2e)
        time.sleep(.3)
        assert tomllib.loads(path.read_text(encoding="utf8"))["custom"]["bindings"]["audio.toggle_mute"]==["Ctrl+Shift+P"]
        key(27)
        press(hwnd,16,0x78)
        down(2)
        down(1)
        for ch in "NIGHT":
            press(hwnd,ord(ch))
        press(hwnd,13)
        saved=tomllib.loads(path.read_text(encoding="utf8"))
        assert saved["active"].lower()=="night"
        export=harness.base/"Imported.toml"
        down(3)
        pick(key.proc,export)
        wait_for(key.proc,log,"id=Edit(Export)")
        assert tomllib.loads(export.read_text(encoding="utf8"))["bindings"]["audio.toggle_mute"]==["Ctrl+Shift+P"]
        down(2)
        pick(key.proc,export)
        wait_for(key.proc,log,"id=Edit(Import)")
        assert tomllib.loads(path.read_text(encoding="utf8"))["active"]=="Imported"
        assert "control_error" not in events()
    with harness.launch("shortcuts-restart", "avc") as (log,key,post,size,shot):
        key(32)
        key(ord("M"))
        time.sleep(.4)
        assert "muted=true" not in log.read_text(encoding="utf8")
        post(0x20a,(-120 & 65535)<<16,0)
        time.sleep(.2)
        assert "volume=95" in log.read_text(encoding="utf8")
        key(0x73)
        time.sleep(.7)
        assert "stage=Idle" in log.read_text(encoding="utf8")
    path.write_text("version=999",encoding="utf8")
    with harness.launch("shortcuts-invalid","avc") as (log,key,post,size,shot):
        key(32)
        key(ord("M"))
        time.sleep(.3)
        assert "invalid_shortcuts" in log.read_text(encoding="utf8")
        assert "muted=true" in log.read_text(encoding="utf8")
        assert path.read_text(encoding="utf8")=="version=999"

if __name__=="__main__":
    main()
