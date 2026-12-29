"""T66: adds one large photo twice to a saved scrapbook in the real openscrap window on Windows, and measures how long
the window does not answer after each OK. Runs in the VM's console session. After T59's ui.py.

    python twice.py FOLDER X Y [look]

FOLDER    C:\\t66\\FOLDER\\openscrap.exe is started, on a new copy of C:\\t66\\blank.sbm
X Y       where the only photo in Pictures is in Add a Photo, with the window at 0,0 and 1000 x 700
look      only takes a picture of Add a Photo, to find X Y

It asks the window for an answer (WM_NULL) without a pause, from just before Enter is pressed. The results are in
C:\\t66\\log.txt, and pictures in C:\\t66\\out.
"""
import ctypes
import os
import shutil
import subprocess
import sys
import threading
import time
import traceback
from ctypes import wintypes

from PIL import ImageGrab

B = "C:\\t66\\"
PICTURES = os.path.expanduser("~\\Pictures\\")
ENTER, ESCAPE, CTRL, ALT = 0x0D, 0x1B, 0x11, 0x12
u = ctypes.windll.user32
k = ctypes.windll.kernel32
u.SetProcessDPIAware()
u.SendMessageTimeoutW.argtypes = [wintypes.HWND, wintypes.UINT, wintypes.WPARAM, wintypes.LPARAM, wintypes.UINT,
                                  wintypes.UINT, ctypes.POINTER(ctypes.c_size_t)]
ENUM = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
folder = sys.argv[1]
at = (int(sys.argv[2]), int(sys.argv[3]))


def log(*words):
    with open(B + "log.txt", "a", encoding="utf-8") as file:
        print(folder, *words, file=file)


def window(pid):
    found = []

    def one(h, _):
        owner, title = wintypes.DWORD(), ctypes.create_unicode_buffer(200)
        u.GetWindowThreadProcessId(h, ctypes.byref(owner))
        u.GetWindowTextW(h, title, 200)
        if u.IsWindowVisible(h) and title.value and owner.value == pid:
            found.append(h)
        return True

    end = time.time() + 40
    while not found and time.time() < end:
        time.sleep(0.3)
        u.EnumWindows(ENUM(one), 0)
    return found[0]


def key(*codes):
    for code in codes:
        u.keybd_event(code, u.MapVirtualKeyW(code, 0), 0, 0)
        time.sleep(0.03)
    for code in reversed(codes):
        u.keybd_event(code, u.MapVirtualKeyW(code, 0), 2, 0)
        time.sleep(0.03)


def click(x, y):
    u.SetCursorPos(x, y)
    time.sleep(0.3)
    u.mouse_event(2, 0, 0, 0, 0)
    time.sleep(0.05)
    u.mouse_event(4, 0, 0, 0, 0)


def shot(name):
    ImageGrab.grab().save(B + f"out\\{folder}-{name}.png")


def watch(h, name, seconds, act):
    """The longest wait for an answer, from just before `act` is started on another thread."""
    waits, longest, answer = [], 0, ctypes.c_size_t()
    start = time.perf_counter()
    acting = threading.Timer(0.2, act)
    acting.start()
    while (now := time.perf_counter()) < start + seconds:
        u.SendMessageTimeoutW(h, 0, 0, 0, 0, 60000, ctypes.byref(answer))
        took = (time.perf_counter() - now) * 1000
        longest = max(longest, took)
        if took > 30:
            waits.append((round(now - start, 2), round(took)))
        time.sleep(0.001)
    acting.join()
    log(f"{name}: longest wait {longest:.0f} ms;", *waits)


def stand_still(pid):
    """Every thread of the app is stopped for half a second: the watch must see that."""
    app = k.OpenProcess(0x0800, False, pid)
    ctypes.windll.ntdll.NtSuspendProcess(app)
    time.sleep(0.5)
    ctypes.windll.ntdll.NtResumeProcess(app)
    k.CloseHandle(app)


def pick(h, photo):
    for other in ("plain.jpg", "padded.jpg"):
        if other != photo and os.path.exists(PICTURES + other):
            os.remove(PICTURES + other)
    if not os.path.exists(PICTURES + photo):
        shutil.copy2(B + photo, PICTURES + photo)
    key(CTRL, 0x31)
    time.sleep(2.5)
    if sys.argv[4:] == ["look"]:
        return
    click(*at)
    time.sleep(0.8)
    key(ENTER)
    # Until the preview has read it.
    time.sleep(3 if photo == "plain.jpg" else 8)


def run():
    book = B + "book-" + folder
    shutil.rmtree(book, ignore_errors=True)
    os.makedirs(book)
    os.makedirs(B + "out", exist_ok=True)
    shutil.copy(B + "blank.sbm", book)
    app = subprocess.Popen([B + folder + "\\openscrap.exe", "--editor", book + "\\blank.sbm"])
    try:
        h = window(app.pid)
        time.sleep(3)
        u.SetWindowPos(h, 0, 0, 0, 1000, 700, 0x40)
        key(ALT)
        u.SetForegroundWindow(h)
        time.sleep(1)
        # The Alt above may have opened a menu.
        key(ESCAPE)
        if sys.argv[4:] == ["look"]:
            pick(h, "plain.jpg")
            shot("look")
            return
        watch(h, "stopped on purpose for 500 ms", 2, lambda: stand_still(app.pid))
        for photo in ("plain.jpg", "padded.jpg"):
            pick(h, photo)
            shot(photo + "-properties")
            watch(h, photo + " Cancel", 3, lambda: key(ESCAPE))
            for time_ in ("first", "second"):
                pick(h, photo)
                watch(h, f"{photo} OK the {time_} time", 3 if photo == "plain.jpg" else 10,lambda: key(ENTER))
                shot(f"{photo}-{time_}")
        there = [name for _, _, names in os.walk(book) for name in names if name.endswith(".jpg")]
        log("in the scrapbook:", *there)
    finally:
        app.kill()


try:
    run()
except Exception:
    log(traceback.format_exc())
log("done")
