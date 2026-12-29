"""Desktop smoke for native file picker, track menu, frame export and stop."""
from ctypes import wintypes as w
import ctypes as c
import time
import tomllib
import os
import subprocess
from keys import Callback
from ui_capture import ui,owned_window,wait_for,BIN,BENCH,OUT

ui.IsWindowVisible.argtypes=[w.HWND]
ui.EnumChildWindows.argtypes=[w.HWND,Callback,w.LPARAM]
ui.SendMessageTimeoutW.argtypes=[w.HWND,w.UINT,w.WPARAM,w.LPARAM,w.UINT,w.UINT,c.POINTER(c.c_size_t)]

def owned_controls(proc,parent,kind):
    found=[]
    @Callback
    def visit(h,_):
        owner=w.DWORD()
        ui.GetWindowThreadProcessId(h,c.byref(owner))
        if owner.value==proc.pid and ui.IsWindowVisible(h):
            label=c.create_unicode_buffer(100)
            ui.GetClassNameW(h,label,len(label))
            if label.value==kind:found.append(h)
        return True
    if parent:ui.EnumChildWindows(parent,visit,0)
    else:ui.EnumWindows(visit,0)
    return found

def pick(proc,path):
    for _ in range(75):
        time.sleep(.08)
        ds=owned_controls(proc,None,"#32770")
        if len(ds)!=1:continue
        edits=owned_controls(proc,ds[0],"Edit")
        if len(edits)!=1:continue
        buf=c.create_unicode_buffer(str(path))
        result=c.c_size_t()
        if not ui.SendMessageTimeoutW(edits[0],12,0,c.addressof(buf),2,2000,c.byref(result)) or not result.value:
            raise RuntimeError("Filename field unavailable")
        if not ui.PostMessageW(ds[0],0x111,1,0):raise c.WinError()
        return
    raise RuntimeError("Missing test file dialog or filename field")

def main():
    folder=BENCH/f"dialogs-{os.getpid()}"
    folder.mkdir()
    log=folder/"events.log"
    with log.open("wb") as dest,subprocess.Popen([BIN,"--diagnostics"],stderr=dest,env={**os.environ,"LOCALAPPDATA":str(folder)}) as proc:
        try:
            wait_for(proc,log,"stage=Idle")
            hwnd=owned_window(proc)
            def key(n):
                if not ui.PostMessageW(hwnd,0x100,n,0):raise c.WinError()
            def item(row):
                key(0x5d)
                for _ in range(row):key(40)
                key(13)
            key(9)
            key(13)
            pick(proc,OUT/"avc.mkv")
            wait_for(proc,log,"event=restart")
            key(32)
            wait_for(proc,log,"stage=Paused")
            item(8)
            wait_for(proc,log,"menu=Some(Audio)")
            # The first track has focus as soon as the picker opens.
            key(40)
            key(13)
            wait_for(proc,log,"event=action id=Item(1)")
            item(10)
            wait_for(proc,log,"menu=Some(Subtitles)")
            # Move from Off to the first subtitle.
            key(40)
            key(13)
            wait_for(proc,log,"event=action id=Item(0)")
            # Seek inside the synthetic SRT cue. Wait for the engine restart,
            # so that both exports use the same paused frame.
            for message in (0x201, 0x202):
                if not ui.PostMessageW(hwnd,message,int(message==0x201),(521<<16)|258):
                    raise c.WinError()
            wait_for(proc,log,"position=Some(1.")
            for i in range(2):
                item(18+i)
                path=folder/f"frame-{i}.png"
                pick(proc,path)
                wait_for(proc,log,"event=action id=Screenshot("+("true" if i else "false")+")")
                assert path.read_bytes().startswith(b"\x89PNG")
            assert (folder/"frame-0.png").read_bytes()!=(folder/"frame-1.png").read_bytes()
            item(6)
            wait_for(proc,log,"event=action id=Stop")
            time.sleep(.7)
            assert "stage=Idle" in log.read_text(encoding="utf8").split("event=action id=Stop")[-1]
            assert "event=taskbar stage=Idle percent=None" in log.read_text(encoding="utf8").split("event=action id=Stop")[-1]
            # Navigate from the keyboard-only More menu to Settings > Presets.
            item(3)
            def row(n):
                for _ in range(n):key(40)
                key(13)
            row(9)
            wait_for(proc,log,"menu=Some(Category(Presets))")
            preset=folder/"MinFrame"/"Presets"/"Original.toml"
            row(1)
            pick(proc,preset)
            wait_for(proc,log,"event=action id=Save")
            assert tomllib.loads(preset.read_text(encoding="utf8"))["version"]==1
            row(4)
            row(2)
            renamed=preset.with_name("Renamed.toml")
            pick(proc,renamed)
            wait_for(proc,log,"event=action id=Rename(0)")
            assert renamed.is_file() and not preset.exists()
            row(3)
            external=folder/"external.toml"
            pick(proc,external)
            wait_for(proc,log,"event=action id=Export")
            assert renamed.read_bytes()==external.read_bytes()
            # Change only the test export and check the imported theme persists.
            external.write_text("version=1\n[choices]\ntheme=1",encoding="utf8")
            row(2)
            pick(proc,external)
            wait_for(proc,log,"event=action id=Import")
            prefs=preset.parents[1]/"appearance.toml"
            assert tomllib.loads(prefs.read_text(encoding="utf8"))["choices"]["theme"]==1
            row(4)
            row(1)
            wait_for(proc,log,"event=action id=Load(0)")
            assert tomllib.loads(prefs.read_text(encoding="utf8"))["choices"].get("theme",0)==0
            ui.PostMessageW(hwnd,0x10,0,0)
            assert proc.wait(timeout=8)==0
            print("Open, track selection, two frame exports, stop, presets and close verified")
        finally:
            if proc.poll() is None:proc.kill()

if __name__=="__main__":main()
