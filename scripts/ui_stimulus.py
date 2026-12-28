"""Target a single benchmark child by PID and exact window class."""
from keys import owned_window,ui
import ctypes as c
import sys
import time

class Child:
    pid=int(sys.argv[1])
    @staticmethod
    def poll():
        return None

time.sleep(1.5)
for i in range(14 if sys.argv[2]=="motion" else 1):
    hwnd=owned_window(Child)
    if not ui.PostMessageW(hwnd,0x100,0x5d if i%2==0 else 0x1b,0):
        raise c.WinError()
    time.sleep(.5)
