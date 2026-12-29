"""Exercise the release window's key dispatcher, targeting only our own child process."""
import ctypes as c
from ctypes import wintypes as w
import subprocess
import os
import tempfile
import time
from validate import BIN, BENCH, OUT

ui=c.WinDLL("user32",winmode=0x800)
ui.GetWindowThreadProcessId.argtypes=[w.HWND,c.POINTER(w.DWORD)]
ui.GetClassNameW.argtypes=[w.HWND,w.LPWSTR,c.c_int]
ui.PostMessageW.argtypes=[w.HWND,w.UINT,w.WPARAM,w.LPARAM]
Callback=c.WINFUNCTYPE(w.BOOL,w.HWND,w.LPARAM)

def owned_window(proc):
    found=[]
    @Callback
    def inspect(hwnd,_):
        owner=w.DWORD()
        ui.GetWindowThreadProcessId(hwnd,c.byref(owner))
        if owner.value==proc.pid:
            name=c.create_unicode_buffer(128)
            ui.GetClassNameW(hwnd,name,len(name))
            if name.value=="MinFrame.Window":
                found.append(hwnd)
        return True
    ui.EnumWindows(inspect,0)
    if proc.poll() is not None or len(found)!=1: raise RuntimeError("Test window unavailable")
    return found[0]

def wait_for(proc,log,marker):
    start=time.monotonic()
    while time.monotonic()-start<10 and proc.poll() is None:
        if marker in log.read_text(encoding="utf8"): return
        time.sleep(.05)
    raise RuntimeError("Missing "+marker)

def main():
    BENCH.mkdir(exist_ok=True,parents=True)
    log=BENCH/"keys.log"
    with tempfile.TemporaryDirectory() as tmp, log.open("wb") as dest, subprocess.Popen([BIN,"--diagnostics",OUT/"avc.mkv"],stderr=dest,env={**os.environ,"LOCALAPPDATA":tmp}) as proc:
        try:
            def key(v):
                if not ui.PostMessageW(owned_window(proc),0x100,v,0): raise RuntimeError("PostMessage failed")
            wait_for(proc,log,"event=restart")
            key(0x20)
            key(ord("C"))
            key(0x28)
            ui.PostMessageW(owned_window(proc),0x800c,0,0)
            wait_for(proc,log,"speed=Some(1.1)")
            key(0x27)
            wait_for(proc,log,"position=Some(5.")
            key(13)
            key(13)
            ui.PostMessageW(owned_window(proc),0x800b,0,0)
            wait_for(proc,log,"paused=true")
            key(ord("Z"))
            key(0x20)
            time.sleep(1.3)
            if not ui.PostMessageW(owned_window(proc),0x10,0,0): raise RuntimeError("Close failed")
            if proc.wait(timeout=10)!=0: raise RuntimeError("Shutdown failed")
            print("Speed, paused seek, session recreation and WM_CLOSE verified")
        finally:
            if proc.poll() is None: proc.kill()

if __name__=="__main__":
    main()
