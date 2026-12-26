"""T39: drives openscrap in the Windows VM's console session. Watches C:\\t39\\job.txt, one step a line; writes log.txt and done.txt.

launch [FILE] / click X Y / rclick X Y / dbl X Y [GAP_MS] / key VK / chord VK VK / type TEXT / shot NAME / sleep S / wins / where / front / kill / end
Needs C:\\t39\\probe.exe: openscrap built with its page renderer off (see README.md).
"""
import ctypes, os, subprocess, time, traceback
from ctypes import wintypes
from PIL import ImageGrab

u = ctypes.windll.user32
u.SetProcessDPIAware()
B = "C:\\t39\\"
P = None
os.environ["T39_NO_PICTURES"] = "1"
ENUM = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)


def log(*a):
    with open(B + "log.txt", "a", encoding="utf-8") as f:
        f.write(" ".join(map(str, a)) + "\n")


def wins():
    r = []

    def one(h, _):
        if u.IsWindowVisible(h):
            t, c, p, q = ctypes.create_unicode_buffer(300), ctypes.create_unicode_buffer(99), wintypes.DWORD(), wintypes.RECT()
            u.GetWindowTextW(h, t, 300)
            u.GetClassNameW(h, c, 99)
            u.GetWindowThreadProcessId(h, ctypes.byref(p))
            u.GetWindowRect(h, ctypes.byref(q))
            if P and p.value == P.pid:
                r.append((t.value, c.value, q.left, q.top, q.right, q.bottom))
        return True

    u.EnumWindows(ENUM(one), 0)
    return r


def key(vk, down):
    u.keybd_event(vk, u.MapVirtualKeyW(vk, 0), 0 if down else 2, 0)
    time.sleep(0.05)


def click(x, y, down, up):
    u.SetCursorPos(x, y)
    u.mouse_event(1, 0, 0, 0, 0)
    time.sleep(0.3)
    u.mouse_event(down, 0, 0, 0, 0)
    time.sleep(0.08)
    u.mouse_event(up, 0, 0, 0, 0)


def typed(text):
    for c in text:
        v = u.VkKeyScanW(ord(c))
        if v >> 8 & 1:
            key(0x10, True)
        key(v & 255, True)
        key(v & 255, False)
        if v >> 8 & 1:
            key(0x10, False)


def step(line):
    global P
    w, _, rest = line.partition(" ")
    if w == "launch":
        args = [B + "probe.exe"] + (["--editor", rest] if rest else [])
        P = subprocess.Popen(args, stdout=open(B + "app.txt", "a"), stderr=subprocess.STDOUT)
    elif w in ("click", "rclick", "dbl"):
        x, y, *gap = map(int, rest.split())
        d = (8, 16) if w == "rclick" else (2, 4)
        click(x, y, *d)
        if w == "dbl":
            start = time.time()
            for what in (2, 4):
                time.sleep((gap[0] if gap else 60) / 1000)
                u.mouse_event(what, 0, 0, 0, 0)
            log("second click took ms", round((time.time() - start) * 1000))
    elif w == "key":
        key(int(rest, 0), True)
        key(int(rest, 0), False)
    elif w == "chord":
        a, b = (int(v, 0) for v in rest.split())
        key(a, True), key(b, True), key(b, False), key(a, False)
    elif w == "type":
        typed(rest)
    elif w == "shot":
        ImageGrab.grab(all_screens=True).save(B + "out\\" + rest + ".png")
    elif w == "sleep":
        time.sleep(float(rest))
    elif w == "wins":
        log("wins", wins(), "exit", P.poll() if P else None)
    elif w == "where":
        q = wintypes.POINT()
        u.GetCursorPos(ctypes.byref(q))
        u.WindowFromPoint.argtypes = [wintypes.POINT]
        f = u.GetForegroundWindow()
        c = ctypes.create_unicode_buffer(99)
        u.GetClassNameW(f, c, 99)
        d = ctypes.create_unicode_buffer(99)
        u.GetClassNameW(u.WindowFromPoint(q), d, 99)
        log("cursor", q.x, q.y, "foreground", c.value, "under", d.value)
    elif w == "front":
        u.SetForegroundWindow(u.FindWindowW("Window Class", None))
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
