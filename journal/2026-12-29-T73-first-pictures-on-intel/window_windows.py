"""T73: starts openscrap in the Windows VM's own session and measures how long its window does not answer.

It asks the window for an answer (WM_NULL) without a pause from the moment it is visible.
Runs C:\\t73\\openscrap.exe on the scrapbook given, twice, for SECONDS each; writes log.txt, a picture per
run, and done.txt.

    python window_windows.py SCRAPBOOK SECONDS
"""
import ctypes
import os
import subprocess
import sys
import time
from ctypes import wintypes

B = "C:\\t73\\"
u = ctypes.windll.user32
u.SetProcessDPIAware()
u.SendMessageTimeoutW.argtypes = [wintypes.HWND, wintypes.UINT, wintypes.WPARAM, wintypes.LPARAM, wintypes.UINT,
                                  wintypes.UINT, ctypes.POINTER(ctypes.c_size_t)]
ENUM = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)


def log(*a):
    with open(B + "log.txt", "a", encoding="utf-8") as f:
        f.write(" ".join(map(str, a)) + "\n")


def window_of(pid):
    found = []

    def one(h, _):
        owner = wintypes.DWORD()
        u.GetWindowThreadProcessId(h, ctypes.byref(owner))
        if owner.value == pid and u.IsWindowVisible(h) and u.GetWindowTextLengthW(h):
            found.append(h)
        return True

    u.EnumWindows(ENUM(one), 0)
    return found[0] if found else None


def run(name, scrapbook, seconds):
    with open(B + name + "-app.txt", "w") as said:
        app = subprocess.Popen([B + "openscrap.exe", "--editor", scrapbook], stdout=said, stderr=said)
    try:
        began = time.perf_counter()
        while not (h := window_of(app.pid)):
            if app.poll() is not None or time.perf_counter() - began > 60:
                return log(name, "no window; exit code", app.poll())
            time.sleep(0.002)
        seen, waits, answer = time.perf_counter(), [], ctypes.c_size_t()
        while (now := time.perf_counter()) < seen + seconds:
            u.SendMessageTimeoutW(h, 0, 0, 0, 0, 30000, ctypes.byref(answer))
            took = time.perf_counter() - now
            if took > 0.05:
                waits.append((round(now - seen, 2), round(took * 1000)))
            time.sleep(0.001)
        log(f"{name}: window seen after {seen - began:.2f} s; {len(waits)} waits over 50 ms, longest",
            max((w for _, w in waits), default=0), "ms; (s after it is seen, ms):", *waits)
        from PIL import ImageGrab
        ImageGrab.grab().save(B + name + ".png")
    finally:
        app.kill()
        app.wait()


try:
    for name in ("first", "second"):
        run(name, sys.argv[1], float(sys.argv[2]))
except Exception as e:
    log("ERR", repr(e))
finally:
    open(B + "done.txt", "w").close()
    os._exit(0)
