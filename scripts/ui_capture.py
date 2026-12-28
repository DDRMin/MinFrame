"""Diagnostic stills of our visible test window only. Never used by the player."""
import ctypes as c
from ctypes import wintypes as w
import subprocess
import time
from keys import ui, owned_window, wait_for, BIN, BENCH, OUT

ui.SetProcessDpiAwarenessContext(c.c_void_p(-4))
ui.GetClientRect.argtypes=[w.HWND,c.POINTER(w.RECT)]
ui.ClientToScreen.argtypes=[w.HWND,c.POINTER(w.POINT)]
ui.GetForegroundWindow.restype=w.HWND
ui.WindowFromPoint.argtypes=[w.POINT]
ui.WindowFromPoint.restype=w.HWND

def capture(proc,name):
    hwnd=owned_window(proc)
    rect=w.RECT()
    pt=w.POINT()
    if not ui.GetClientRect(hwnd,c.byref(rect)) or not ui.ClientToScreen(hwnd,c.byref(pt)):
        raise RuntimeError("Missing client")
    for _ in range(6):
        if all(ui.WindowFromPoint(w.POINT(pt.x+x,pt.y+y))==hwnd
               for y in range(8,rect.bottom-8,12) for x in range(8,rect.right-8,12)):
            break
        time.sleep(.1)
    else:
        raise RuntimeError("Test window obscured")
    subprocess.run(["ffmpeg","-loglevel","error","-y","-f","gdigrab","-draw_mouse","0",
        "-offset_x",str(pt.x),"-offset_y",str(pt.y),"-video_size",f"{rect.right}x{rect.bottom}",
        "-i","desktop","-frames:v","1",BENCH/(name+".png")],check=True,timeout=8)

if __name__=="__main__":
    log=BENCH/"probe.log"
    with log.open("wb") as dest,subprocess.Popen([BIN,OUT/"avc.mkv"],stderr=dest) as child:
        try:
            wait_for(child,log,"event=restart")
            for n in range(2):
                time.sleep(.65)
                capture(child,f"player{n}")
        finally:
            if child.poll() is None:
                ui.PostMessageW(owned_window(child),0x10,0,0)
                child.wait(timeout=8)
