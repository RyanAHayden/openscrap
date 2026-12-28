"""F82: in the Windows VM's console session, starts the unpacked Windows download and looks at its status bar.

python ui.py FOLDER NAME [SECONDS [FILE.sbm]]   start FOLDER\\openscrap.exe --editor [FILE.sbm], wait (DirectX 12
                                     only, unless NAME is "default" or "welcome"; "welcome" also leaves out --editor),
                                     screenshot C:\\f82\\NAME.png, write its windows, its DXC files and its exit code
                                     to C:\\f82\\NAME.txt, end it
"""
import ctypes, os, subprocess, sys, time
from ctypes import wintypes
from PIL import ImageGrab

B = "C:\\f82\\"
u = ctypes.windll.user32
u.SetProcessDPIAware()
folder, name = sys.argv[1:3]
wait = float(sys.argv[3]) if len(sys.argv) > 3 else 25
args = [] if name == "welcome" else ["--editor", *sys.argv[4:]]  # "welcome": as a double-click starts it
if name not in ("default", "welcome"):
    os.environ["WGPU_BACKEND"] = "dx12"
out = open(B + name + ".txt", "w")
p = subprocess.Popen([os.path.join(folder, "openscrap.exe"), *args], stdout=out, stderr=subprocess.STDOUT)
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
modules = subprocess.run(["tasklist", "/m", "dx*", "/fi", f"PID eq {p.pid}"], capture_output=True, text=True).stdout
print(modules, file=out, flush=True)
code = p.poll()
print("exit:", "still running" if code is None else hex(code & 0xFFFFFFFF), file=out, flush=True)
ImageGrab.grab(all_screens=True).save(B + name + ".png")
if code is None:
    p.kill()
out.close()
open(B + name + ".done", "w").close()
