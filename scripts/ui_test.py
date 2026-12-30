"""Exercise only our own release windows, with isolated local appearance settings."""
import argparse
import ctypes as c
from ctypes import wintypes as w
from contextlib import contextmanager
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import time
import tomllib
from ui_capture import ui,owned_window,wait_for,capture,BIN,BENCH,OUT

ui.SetWindowPos.argtypes=[w.HWND,w.HWND,c.c_int,c.c_int,c.c_int,c.c_int,w.UINT]
base=BENCH/f"ui-test-{os.getpid()}"
capture_enabled=True
prefs=base/"MinFrame"/"appearance.toml"

ui.IsZoomed.argtypes=[w.HWND]
ui.GetClassLongPtrW.argtypes=[w.HWND,c.c_int]
ui.GetClassLongPtrW.restype=c.c_size_t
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
    path=OUT/(case+".mkv") if isinstance(case,str) else case
    args=[BIN,"--diagnostics"]+([path] if path else [])
    with log.open("wb") as dest,subprocess.Popen(args,stderr=dest,env={**os.environ,"LOCALAPPDATA":str(base)}) as proc:
        try:
            wait_for(proc,log,"event=restart" if case else "stage=Idle")
            hwnd=owned_window(proc)
            assert ui.GetClassLongPtrW(hwnd,-14), "Missing window class icon"
            for kind in (0,1):
                icon=c.c_size_t()
                if not ui.SendMessageTimeoutW(hwnd,0x7f,kind,0,2,1500,c.byref(icon)):raise c.WinError()
                assert icon.value, "Missing DPI-specific window icon"
            if not ui.SetWindowPos(hwnd,-1,130,140,0,0,1):raise c.WinError()
            ui.SetForegroundWindow(hwnd)
            def post(msg,value=0,pos=0):
                if not ui.PostMessageW(hwnd,msg,value,pos):raise c.WinError()
            def key(value):post(0x100,value)
            key.hwnd=hwnd
            key.proc=proc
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
            events=log.read_text(encoding="utf8")
            for failure in ("overlay_retry", "logo_unavailable", "highlight_fallback", "subtitle_position_failed"):
                if failure in events:raise RuntimeError(f"{name} reported {failure}")
            print(name,"OK",flush=True)
        finally:
            if proc.poll() is None:proc.kill()

def check_series():
    with tempfile.TemporaryDirectory(dir=base) as folder:
        root=Path(folder)
        names=["Series S01E01.mkv","Series S01E2.mkv","Series S01E10.mkv","Other S01E03.mkv"]
        for name in names:
            shutil.copyfile(OUT/"avc.mkv",root/name)
        with launch("series",root/names[1],"layout=4\nmaterial=1\nchrome=1\nvisibility=1") as (log,key,post,size,shot):
            key(32)
            time.sleep(.3)
            for row,tag in [(8,"audio"),(10,"subtitles"),(12,"playlist")]:
                key(0x5d)
                for _ in range(row):key(40)
                key(13)
                shot(tag)
                assert f"menu=Some({tag.title()})" in log.read_text(encoding="utf8")
                key(27)
            key(32)
            key(39)
            for _ in range(125):
                time.sleep(.1)
                events=log.read_text(encoding="utf8")
                if names[2] in events:break
            played=[line for line in events.splitlines() if 'key="filename"' in line]
            assert names[1] in played[0] and names[2] in played[-1] and events.count("event=eof ")==1,played
            assert "event=taskbar stage=Loading percent=None" in events.split("event=eof ")[-1]

def check_taskbar():
    with launch("taskbar","avc","visibility=1") as (log,key,post,size,shot):
        def progress():
            events=log.read_text(encoding="utf8")
            assert "taskbar_unavailable" not in events
            return re.findall(r"event=taskbar stage=(\w+) percent=Some\((\d+)\)",events)
        post(0x112,0xf020)  # SC_MINIMIZE
        time.sleep(.5)
        first=progress()[-1]
        time.sleep(1.)
        last=progress()[-1]
        assert first[0]==last[0]=="Playing" and int(last[1])>int(first[1]),(first,last)
        post(0x112,0xf120)  # SC_RESTORE
        key(32)
        time.sleep(.45)
        paused=progress()
        assert paused[-1][0]=="Paused",paused
        time.sleep(.55)
        assert progress()==paused,"Progress changed during pause"
        key(32)
        time.sleep(.45)
        assert progress()[-1][0]=="Playing"

def check_popup_clicks():
    with launch("popup-clicks","avc","layout=4\nvisibility=1") as (log,key,post,size,shot):
        scale=ui.GetDpiForWindow(key.hwnd)/96
        size(round(660*scale),round(380*scale))
        client=w.RECT()
        if not ui.GetClientRect(key.hwnd,c.byref(client)):raise c.WinError()
        # Wide layout, measured from the right edge of the client in logical units.
        row=client.bottom-round(52*scale)
        def button(inset):
            return (row<<16)|(client.right-round(inset*scale))
        audio,subtitles,playlist=map(button,(173,213,133))
        play=(row<<16)|(client.right//2)
        video=(round(72*scale)<<16)|round(72*scale)
        def click(point):
            post(0x201,1,point)
            post(0x202,0,point)

        click(audio)
        click(subtitles)
        click(playlist)
        click(play)
        wait_for(key.proc,log,"event=ui stage=Paused")
        click(audio)
        click(audio)  # The active trigger closes its own menu.
        click(subtitles)
        click(video)
        time.sleep(ui.GetDoubleClickTime()/1000+.2)
        events=log.read_text(encoding="utf8")
        assert re.findall(r"event=action id=Button\((\w+)\)",events)==[
            "Audio","Subtitles","Playlist","Play","Audio","Subtitles","Play"]
        assert "stage=Playing" in events.split("event=action")[-1]

def check_timeline():
    with launch("timeline","avc","layout=4\nmaterial=1\nvisibility=1\nmotion=3") as (log,key,post,size,shot):
        scale=ui.GetDpiForWindow(key.hwnd)/96
        size(round(660*scale),round(380*scale))
        client=w.RECT()
        if not ui.GetClientRect(key.hwnd,c.byref(client)):raise c.WinError()
        # Press the outer edge of the enlarged Wide play/pause target.
        play=((client.bottom-round(52*scale))<<16)|int(client.right/2+20.5*scale)
        post(0x200,0,play)
        post(0x201,1,play)
        post(0x202,0,play)
        wait_for(key.proc,log,"event=ui stage=Paused")
        inset=97*scale
        def point(fraction):
            return ((client.bottom-round(86*scale))<<16)|round(inset+(client.right-2*inset)*fraction)
        def reports():
            return log.read_text(encoding="utf8").split("event=ui_commit message=514 ")[2:]
        targets=[.75,.25,.6]
        for fraction in targets:
            post(0x201,1,point(.5))
            post(0x200,1,point(fraction))
            post(0x202,0,point(fraction))
        pattern=r"timeline=Some\(([\d.]+)\)"
        for _ in range(120):
            time.sleep(.025)
            commits=reports()
            if len(commits)==len(targets) and re.search(r"event=restart .*position=Some\(6\.",commits[-1]):break
        else:raise AssertionError(commits)
        for target,commit in zip(targets,commits):
            # Check the actual slider value on button-up, before any wakeup.
            values=re.findall(pattern,commit)
            assert values and abs(float(values[0])-target)<.003,values
        assert all(abs(float(v)-targets[-1])<.01 for v in values),values
        key(32)
        # A single backward click while playing must hand back to the live clock.
        post(0x201,1,point(.2))
        post(0x202,0,point(.2))
        for _ in range(30):
            post(0x800c)
            time.sleep(.08)
            commits=reports()
            values=re.findall(pattern,commits[-1])
            if len(commits)==4 and values and .23<float(values[-1])<.4:break
        else:raise AssertionError(commits)
        assert abs(float(values[0])-.2)<.003 and all(.19<float(v)<.4 for v in values),values

def check_fullscreen_controls():
    choices="layout=4\nmaterial=1\nchrome=1\ntimeout=0"
    with launch("fullscreen-controls","avc",choices) as (log,key,post,size,shot):
        def check(visible,stage="Playing"):
            offset=log.stat().st_size
            post(0x800c)
            for _ in range(40):
                time.sleep(.025)
                events=log.read_bytes()[offset:].decode("utf8",errors="replace")
                if "event=sample " in events and "event=ui " in events:break
            reports=[line for line in events.splitlines() if line.startswith("event=ui ")]
            assert reports and f"stage={stage}" in reports[-1],events
            assert ("effective=Some(" in reports[-1])==visible,reports[-1]

        key(13)
        wait_for(key.proc,log,"event=action id=Button(Fullscreen)")
        time.sleep(.5)
        client=w.RECT()
        if not ui.GetClientRect(key.hwnd,c.byref(client)):raise c.WinError()
        scale=ui.GetDpiForWindow(key.hwnd)/96
        def move(y,x=client.right//2):
            post(0x200,0,(y<<16)|x)

        def positions():
            events=log.read_bytes()[start:].decode("utf8",errors="replace")
            return list(map(int,re.findall(r"event=subtitle_position percent=(\d+)",events)))

        def restored(*,fullscreen=True):
            for _ in range(65):
                # Real pointer traffic can pin the bar while we wait for the timer.
                # Keep the simulated pointer on video without moving the desktop cursor.
                if fullscreen:move(client.bottom//2)
                time.sleep(.04)
                if positions()[-1:]==[100]:return
            raise AssertionError(positions())

        move(client.bottom//2)
        check(False)
        start=log.stat().st_size
        move(client.bottom-1,0)
        check(True)
        move(client.bottom-1,client.right-1)
        check(True)
        # Cross the top edge of the Wide bar by one physical pixel.
        top=client.bottom-int(134*scale)
        move(top-1)
        check(False)
        restored()
        # Reverse an exit. With motion enabled there should be no subtitle bounce.
        move(top)
        move(top-1)
        move(top)
        check(True)
        if "motion_ms=185" in log.read_text(encoding="utf8"):
            assert positions().count(100)==1,positions()
        move(top-1)
        check(False)
        restored()
        key(32)
        check(True,"Paused")
        key(32)
        check(False)
        restored()
        key(ord("M"))
        check(True)
        restored()
        check(False)
        values=positions()
        assert values[0]<100 and values==[values[0],100]*values.count(100),values
        key(13)
        check(True)
        assert positions()[-1]<100,positions()
        post(0x2a3)
        restored(fullscreen=False)
        check(False)

def check_bar_preference():
    with launch("bar-preference","avc","layout=4\ntimeout=0\nmotion=3") as (log,key,post,size,shot):
        key(0x74)  # F5, Window & visibility, Playback bar
        for _ in range(6):key(40)
        key(13)
        key(40)
        key(39)
        wait_for(key.proc,log,"event=action id=Choice(Visibility)")
        assert tomllib.loads(prefs.read_text(encoding="utf8"))["choices"]["visibility"]==1
        key(27)
        for _ in range(2):
            key(13)
            post(0x2a3)
            time.sleep(1.3)
            offset=log.stat().st_size
            post(0x800c)
            for _ in range(40):
                time.sleep(.025)
                if b"event=sample " in log.read_bytes()[offset:]:break
            events=log.read_text(encoding="utf8")
            reports=[line for line in events.splitlines() if line.startswith("event=ui ")]
            assert "visible=true" in reports[-1] and "effective=Some(" in reports[-1],reports[-1]
            assert int(re.findall(r"event=subtitle_position percent=(\d+)",events)[-1])<100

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
    check_series()
    check_taskbar()
    check_popup_clicks()
    check_timeline()
    check_fullscreen_controls()
    check_bar_preference()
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
        assert "event=taskbar stage=Paused percent=Some(50)" in log.read_text(encoding="utf8")
        post(0x205,0,(200<<16)|800)
        shot("context")
        key(27)
        size(610,440)
        shot("narrow")
        key(13)
        shot("fullscreen")
        key(13)
        post(0x800b)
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
        # Leave the transport before testing inactivity, without moving the desktop cursor.
        time.sleep(.25)
        post(0x2a3)
        time.sleep(1.25)
        for _ in range(10):
            post(0x800c)
            time.sleep(.2)
            reports=[s for s in log.read_text(encoding="utf8").splitlines() if s.startswith("event=ui stage=Playing ")]
            if reports and "visible=false" in reports[-1]:break
        assert "visible=false" in reports[-1]
        key(0x78)
        shot("recovered")

if __name__=="__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("--no-capture",action="store_true",help="Exercise controls without recording the desktop")
    capture_enabled=not parser.parse_args().no_capture
    main()
