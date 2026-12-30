"""In the VM's own session: show only the Intel card's monitor, then write down the screens."""
import ctypes
import subprocess
import time
from ctypes import wintypes

u = ctypes.windll.user32


class Device(ctypes.Structure):
    _fields_ = [("cb", wintypes.DWORD), ("name", wintypes.WCHAR * 32), ("text", wintypes.WCHAR * 128),
                ("flags", wintypes.DWORD), ("id", wintypes.WCHAR * 128), ("key", wintypes.WCHAR * 128)]


def screens():
    lines, i = [], 0
    while True:
        d = Device(cb=ctypes.sizeof(Device))
        if not u.EnumDisplayDevicesW(None, i, ctypes.byref(d), 0):
            return lines
        lines.append(f"{d.name} {d.text} attached={d.flags & 1} primary={bool(d.flags & 4)}")
        i += 1


out = ["before"] + screens()
subprocess.run(["C:\\Windows\\System32\\DisplaySwitch.exe", "/external"])
time.sleep(6)
out += ["after"] + screens() + [f"size {u.GetSystemMetrics(0)} x {u.GetSystemMetrics(1)}"]
open("C:\\t73\\screens.txt", "w").write("\n".join(out))
