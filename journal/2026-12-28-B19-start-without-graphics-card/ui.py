"""B19: in the Windows VM's console session, starts openscrap on Windows' software renderer and looks.

python ui.py EXE NAME [SECONDS] [--any]   start C:\\b19\\EXE --editor (DirectX 12 only, --any: as it chooses), wait, screenshot C:\\b19\\NAME.png,
                                  write its windows, its exit code and what it printed to C:\\b19\\NAME.txt, end it
"""
import ctypes, os, subprocess, sys, time
from ctypes import wintypes
from PIL import ImageGrab

B = "C:\\b19\\"
u = ctypes.windll.user32
u.SetProcessDPIAware()
exe, name = sys.argv[1:3]
wait = float(sys.argv[3]) if len(sys.argv) > 3 else 25
if "--any" not in sys.argv:
    os.environ["WGPU_BACKEND"] = "dx12"
out = open(B + name + ".txt", "w")
p = subprocess.Popen([B + exe, "--editor"], stdout=out, stderr=subprocess.STDOUT)
time.sleep(wait)


def one(h, _):
    t, pid = ctypes.create_unicode_buffer(300), wintypes.DWORD()
    u.GetWindowTextW(h, t, 300)
    u.GetWindowThreadProcessId(h, ctypes.byref(pid))
    if u.IsWindowVisible(h) and pid.value == p.pid:
        print("window:", t.value, "| hung:", u.IsHungAppWindow(h), file=out, flush=True)
        if "openscrap" == t.value.lower():
            u.SetWindowPos(h, 0, 0, 0, 1000, 720, 0x40)
    return True


u.EnumWindows(ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)(one), 0)
time.sleep(4)
code = p.poll()
print("exit:", "still running" if code is None else hex(code & 0xFFFFFFFF), file=out, flush=True)
ImageGrab.grab(all_screens=True).save(B + name + ".png")
if code is None:
    p.kill()
out.close()
open(B + name + ".done", "w").close()
