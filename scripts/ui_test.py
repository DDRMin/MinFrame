"""Exercise only our own release windows, with isolated local appearance settings."""
import argparse
import ctypes as c
from ctypes import wintypes as w
from contextlib import contextmanager
import os
import subprocess
import time
import tomllib
from ui_capture import ui,owned_window,wait_for,capture,BIN,BENCH,OUT

ui.SetWindowPos.argtypes=[w.HWND,w.HWND,c.c_int,c.c_int,c.c_int,c.c_int,w.UINT]
base=BENCH/f"ui-test-{os.getpid()}"
capture_enabled=True
prefs=base/"MinFrame"/"appearance.toml"

ui.IsZoomed.argtypes=[w.HWND]
ui.GetDpiForWindow.argtypes=[w.HWND]
ui.SendMessageTimeoutW.argtypes=[w.HWND,w.UINT,w.WPARAM,w.LPARAM,w.UINT,w.UINT,c.POINTER(c.c_size_t)]

def check_caption(hwnd,post):
    """Exercise native non-client hit testing, capture cancellation and restore."""
    def bounds():
        r=w.RECT()
        if not ui.GetClientRect(hwnd,c.byref(r)):raise c.WinError()
        return r.right,r.bottom
    original=bounds()
    for cancel,expected in [(True,False),(False,True),(False,False)]:
        scale=ui.GetDpiForWindow(hwnd)/96
        x,y=bounds()[0]-round(63*scale),round(15*scale)
        pt=w.POINT(x,y)
        if not ui.ClientToScreen(hwnd,c.byref(pt)):raise c.WinError()
        screen=((pt.y&65535)<<16)|(pt.x&65535)
        hit=c.c_size_t()
        if not ui.SendMessageTimeoutW(hwnd,0x84,0,screen,2,1500,c.byref(hit)):raise c.WinError()
        assert hit.value==9,("Expected HTMAXBUTTON",hit.value)
        post(0xa1,hit.value,screen)
        time.sleep(.09)
        post(0x202,0,(y<<16)|(x//2 if cancel else x))
        time.sleep(.45)
        assert bool(ui.IsZoomed(hwnd))==expected,("Unexpected zoom state",expected,bounds())
    assert bounds()==original,(bounds(),original)

@contextmanager
def launch(name,case=None,choices=None,*,caption=False):
    log=BENCH/("ui-"+name+".log")
    if choices is not None:
        prefs.write_text("version=1\n[choices]\n"+choices,encoding="utf8")
    args=[BIN,"--diagnostics"]+([OUT/(case+".mkv")] if case else [])
    with log.open("wb") as dest,subprocess.Popen(args,stderr=dest,env={**os.environ,"LOCALAPPDATA":str(base)}) as proc:
        try:
            wait_for(proc,log,"event=restart" if case else "stage=Idle")
            hwnd=owned_window(proc)
            if not ui.SetWindowPos(hwnd,-1,130,140,0,0,1):raise c.WinError()
            ui.SetForegroundWindow(hwnd)
            def post(msg,value=0,pos=0):
                if not ui.PostMessageW(hwnd,msg,value,pos):raise c.WinError()
            def key(value):post(0x100,value)
            def size(width,height):
                if not ui.SetWindowPos(hwnd,None,0,0,width,height,6):raise c.WinError()
            def shot(tag):
                time.sleep(.36)
                if capture_enabled:
                    capture(proc,tag)
            if caption:
                time.sleep(.25)
                check_caption(hwnd,post)
            yield log,key,post,size,shot
            if proc.poll() is None:post(0x10)
            if proc.wait(timeout=10)!=0:raise RuntimeError(f"{name} failed")
            if "overlay_retry" in log.read_text(encoding="utf8"):raise RuntimeError("Overlay fallback")
            print(name,"OK",flush=True)
        finally:
            if proc.poll() is None:proc.kill()

def main():
    prefs.parent.mkdir(parents=True,exist_ok=True)
    with launch("corrupt",choices="theme=987") as (log,key,post,size,shot):
        assert "invalid_preferences" in log.read_text(encoding="utf8")
        assert "theme=Dark" in log.read_text(encoding="utf8")
        assert "theme=987" in prefs.read_text(encoding="utf8")
    with launch("caption",choices="chrome=1",caption=True) as (log,key,post,size,shot):
        assert log.read_text(encoding="utf8").count("event=action id=Maximize")==2
    with launch("idle",choices="motion=3") as (log,key,post,size,shot):
        shot("idle")
        key(0x5d)
        time.sleep(.25)
        assert "menu=Some(More)" in log.read_text(encoding="utf8")
        # Close button, Open, Folder, Settings, Appearance.
        for _ in range(4):key(40)
        key(13)
        key(40)
        key(39)
        shot("appearance")
        assert tomllib.loads(prefs.read_text(encoding="utf8"))["choices"]["theme"]==1
        key(27)
        shot("light")
    with launch("restore") as (log,key,post,size,shot):
        assert "theme=Light" in log.read_text(encoding="utf8")
    with launch("transport","avc","visibility=1") as (log,key,post,size,shot):
        shot("frosted")
        # Pause at the centered transport button and drag the seekbar to halfway.
        pos=(534<<16)|548
        post(0x201,1,pos)
        post(0x202,0,pos)
        time.sleep(.3)
        assert "stage=Paused" in log.read_text(encoding="utf8")
        post(0x201,1,(466<<16)|190)
        post(0x200,1,(466<<16)|548)
        post(0x202,0,(466<<16)|548)
        time.sleep(.55)
        assert "position=Some(5." in log.read_text(encoding="utf8")
        post(0x205,0,(200<<16)|800)
        shot("context")
        key(27)
        size(610,440)
        shot("narrow")
        key(0x7a)
        shot("fullscreen")
        key(0x7a)
        key(0x52)
        time.sleep(.95)
        assert "event=restored" in log.read_text(encoding="utf8")
    cases=[
        ("wide","avc","layout=4\nmaterial=1\nchrome=1"),
        ("liquid","widevfr","material=1\nlens=2\nchrome=2"),
        ("compact","portrait","layout=2\nmaterial=2\ntheme=1"),
        ("classic","steps10","layout=1\nmaterial=3\ntheme=2"),
        ("minimal","black","layout=3\nmaterial=3\ntheme=2\nmotion=3"),
        ("large","hevc60","accent=1\nchrome=1"),
    ]
    for name,case,choices in cases:
        with launch(name,case,choices+"\nvisibility=1") as (log,key,post,size,shot):
            if name=="large":size(1590,990)
            shot(name)
            if name=="liquid":shot("liquid2")
    with launch("motion","avc","layout=4\nmaterial=1\nchrome=1\nmotion=1\nvisibility=1") as (log,key,post,size,shot):
        # Reverse the glyph mid-animation, then dismiss and reopen an entering popup.
        for _ in range(4):
            key(32)
            time.sleep(.09)
        for k in (0x5d,27,0x5d,40,40,40,13,27):
            key(k)
            time.sleep(.07)
        time.sleep(.45)
        events=log.read_text(encoding="utf8")
        assert events.count("event=action id=Button(Play)")==4
        assert "menu=Some(Settings)" in events and "stage=Playing" in events.split("event=action")[-1]
    with launch("styles","avc","material=1\nchrome=1\nvisibility=1") as (log,key,post,size,shot):
        # Physical client 1096x668. Appearance fits this window at one pixel per logical unit.
        key(0x5d)
        for _ in range(4):key(40)
        key(13)
        time.sleep(.45)
        assert "menu=Some(Category(Appearance))" in log.read_text(encoding="utf8")
        def click(x,y):
            point=(y<<16)|x
            post(0x201,1,point)
            post(0x202,0,point)
            time.sleep(.2)
        click(772,74)
        assert tomllib.loads(prefs.read_text(encoding="utf8"))["choices"]["transparency"]==0
        click(772,74)
        click(724,133)
        assert tomllib.loads(prefs.read_text(encoding="utf8"))["choices"]["opacity"]!=6
        click(1045,554)
        assert tomllib.loads(prefs.read_text(encoding="utf8"))["choices"]["layout"]==4
        click(948,554)
        assert tomllib.loads(prefs.read_text(encoding="utf8"))["choices"]["layout"]==1
        shot("styles")
        key(27)
    with launch("hide","avc","timeout=0") as (log,key,post,size,shot):
        time.sleep(1.6)
        key(0x49)
        time.sleep(.1)
        assert "visible=false" in log.read_text(encoding="utf8").split("stage=Playing")[-1]
        key(0x78)
        shot("recovered")

if __name__=="__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("--no-capture",action="store_true",help="Exercise controls without recording the desktop")
    capture_enabled=not parser.parse_args().no_capture
    main()
