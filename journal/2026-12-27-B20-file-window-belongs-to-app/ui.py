"""B20: drives openscrap (T42's driver, with `wins` telling which window owns which) in the Windows VM's console session. Watches C:\\b20\\job.txt, one step a line;
writes log.txt and done.txt.

launch EXE            start C:\\b20\\EXE.exe
explorer DIR          open DIR in an Explorer window
place TITLE X Y W H   move the first window whose title has TITLE (_ for a space) there, and to the front
drag X Y X2 Y2 [STILL [X3 Y3]] press at the first point, move to the second, rest STILL seconds, let go. X3 Y3: then
                      move on there at once, over 0.2 s; without it the pointer stays where it let go
click X Y / rclick X Y / dbl X Y / move X Y / key VK / chord VK VK / type TEXT / shot NAME / sleep S / wins / kill / end
"""
import ctypes, os, subprocess, time, traceback
from ctypes import wintypes
from PIL import ImageGrab

u = ctypes.windll.user32
u.SetProcessDPIAware()
B = "C:\\b20\\"
P = None
# The VM has no graphics card and openscrap crashes on Windows' own software renderer (B19): Mesa's lavapipe
# (its files beside the program) stands in for a graphics card, so the unchanged build runs. The Vulkan loader
# ignored VK_DRIVER_FILES there: the driver must also be in the registry, see "Setup for later Windows checks" in
# research/adding-pictures.md.
os.environ["VK_DRIVER_FILES"] = B + "lvp_icd.x86_64.json"
os.environ["WGPU_BACKEND"] = "vulkan"
ENUM = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)


def log(*a):
    with open(B + "log.txt", "a", encoding="utf-8") as f:
        f.write(" ".join(map(str, a)) + "\n")


def wins():
    r = []

    def one(h, _):
        t, q = ctypes.create_unicode_buffer(300), wintypes.RECT()
        u.GetWindowTextW(h, t, 300)
        u.GetWindowRect(h, ctypes.byref(q))
        if u.IsWindowVisible(h) and t.value:
            u.GetWindow.restype = wintypes.HWND
            owner = u.GetWindow(h, 4)
            r.append((h, t.value, q.left, q.top, q.right, q.bottom, "owner", owner, "enabled", u.IsWindowEnabled(h)))
        return True

    u.EnumWindows(ENUM(one), 0)
    return r


def key(vk, down):
    u.keybd_event(vk, u.MapVirtualKeyW(vk, 0), 0 if down else 2, 0)
    time.sleep(0.05)


def move(x, y):
    # A real (relative or absolute) mouse input, so Windows sees the mouse move, not only the pointer jump.
    w, h = u.GetSystemMetrics(0), u.GetSystemMetrics(1)
    u.mouse_event(0x8001, int((x + 0.5) * 65536 / w), int((y + 0.5) * 65536 / h), 0, 0)


def press(down):
    u.mouse_event(2 if down else 4, 0, 0, 0, 0)


def drag(x, y, x2, y2, still=0.6, x3=None, y3=None):
    move(x, y)
    time.sleep(0.4)
    press(True)
    time.sleep(0.3)
    for i in range(1, 31):
        move(x + (x2 - x) * i / 30, y + (y2 - y) * i / 30)
        time.sleep(0.03)
    time.sleep(still)
    press(False)
    for i in range(1, 11) if x3 is not None else ():
        move(x2 + (x3 - x2) * i / 10, y2 + (y3 - y2) * i / 10)
        time.sleep(0.02)


def step(line):
    global P
    w, _, rest = line.partition(" ")
    a = rest.split()
    if w == "launch":
        args = [B + rest + ".exe", "--editor"]
        P = subprocess.Popen(args, stdout=open(B + "app.txt", "a"), stderr=subprocess.STDOUT)
    elif w == "explorer":
        subprocess.Popen(["explorer.exe", rest])
    elif w == "place":
        for h, title, *_ in wins():
            if a[0].replace("_", " ") in title:
                u.ShowWindow(h, 9)
                u.SetWindowPos(h, 0, *map(int, a[1:5]), 0x40)
                key(0x12, True)
                u.SetForegroundWindow(h)
                key(0x12, False)
                break
        else:
            log("no window", a[0])
    elif w == "drag":
        drag(*map(int, a[:4]), *map(float, a[4:]))
    elif w == "move":
        move(*map(int, a))
    elif w in ("click", "dbl"):
        move(*map(int, a))
        time.sleep(0.3)
        for _ in range(2 if w == "dbl" else 1):
            press(True)
            time.sleep(0.08)
            press(False)
            time.sleep(0.12)
    elif w == "rclick":
        move(*map(int, a))
        time.sleep(0.3)
        u.mouse_event(8, 0, 0, 0, 0)
        time.sleep(0.08)
        u.mouse_event(16, 0, 0, 0, 0)
    elif w == "key":
        key(int(rest, 0), True)
        key(int(rest, 0), False)
    elif w == "chord":
        m, k = (int(v, 0) for v in a)
        key(m, True), key(k, True), key(k, False), key(m, False)
    elif w == "type":
        for c in rest:
            v = u.VkKeyScanW(ord(c))
            if v >> 8 & 1:
                key(0x10, True)
            key(v & 255, True)
            key(v & 255, False)
            if v >> 8 & 1:
                key(0x10, False)
    elif w == "shot":
        ImageGrab.grab(all_screens=True).save(B + "out\\" + rest + ".png")
    elif w == "sleep":
        time.sleep(float(rest))
    elif w == "wins":
        log("front", u.GetForegroundWindow(), "exit", P.poll() if P else None)
        for one in wins():
            log("  ", *one)
    elif w == "kill":
        P.kill()
    time.sleep(0.4)


os.makedirs(B + "out", exist_ok=True)
end = time.time() + 3 * 3600
while time.time() < end:
    if not os.path.exists(B + "job.txt"):
        time.sleep(0.2)
        continue
    time.sleep(0.2)
    lines = open(B + "job.txt", encoding="utf-8").read().splitlines()
    os.remove(B + "job.txt")
    for line in lines:
        try:
            step(line)
        except Exception:
            log("ERR", line, traceback.format_exc())
    open(B + "done.txt", "w").write("done")
    if "end" in lines:
        break
