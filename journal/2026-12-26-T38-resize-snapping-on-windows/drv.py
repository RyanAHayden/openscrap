"""T38: F36's d.py for the Windows VM's console session. Reads C:\\t38\\job.txt, one step a line, writes C:\\t38\\log.txt.

launch              start the app on a fresh copy of all.sbm, window maximised
view OX OY S        screen = O + page px * S
sel X Y             click a page point
drag X Y DX DY [KEYS [N]]  press at the page point, move DX,DY screen px in N steps, let go. KEYS: s c a held before
                    the press, upper case = pressed after it; R = let Shift go half way; - = none
save NAME           Ctrl+S, log each object that differs from the untouched file
undo                Ctrl+Z, save, log whether the page is back to the untouched file
key VK [ctrl|shift] / shot NAME / sleep S / quit
"""
import ctypes, os, re, shutil, subprocess, sys, time, traceback
from ctypes import wintypes
from PIL import ImageGrab

u = ctypes.windll.user32
u.SetProcessDPIAware()
B = "C:\\t38\\"
OUT = B + "out\\"
os.makedirs(OUT, exist_ok=True)
FILE = B + "work\\all.sbm"
EXE = r"C:\Program Files (x86)\Scrapbook MAX! 2.0\Scrapbook MAX!.exe"
KEYS = {"s": 0x10, "c": 0x11, "a": 0x12}
ENUM = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
P = None
OX = OY = 0.0
S = 1.0
base = {}


def log(*a):
    with open(B + "log.txt", "a", encoding="utf-8") as f:
        f.write(" ".join(map(str, a)) + "\n")


def text(h):
    b = ctypes.create_unicode_buffer(300)
    u.GetWindowTextW(h, b, 300)
    return b.value


def cls(h):
    b = ctypes.create_unicode_buffer(300)
    u.GetClassNameW(h, b, 300)
    return b.value


def tops():
    r = []

    def one(h, _):
        p = wintypes.DWORD()
        u.GetWindowThreadProcessId(h, ctypes.byref(p))
        if p.value == P.pid and u.IsWindowVisible(h):
            r.append(h)
        return True

    u.EnumWindows(ENUM(one), 0)
    return r


def key(vk, down):
    u.keybd_event(vk, u.MapVirtualKeyW(vk, 0), 0 if down else 2, 0)
    time.sleep(0.12)


def chord(mod, vk):
    key(mod, True)
    key(vk, True)
    key(vk, False)
    key(mod, False)


def move(x, y):
    u.SetCursorPos(round(x), round(y))
    u.mouse_event(1, 0, 0, 0, 0)


def drag(x, y, dx, dy, keys="-", n=12):
    x, y = round(OX + x * S), round(OY + y * S)
    keys = keys.replace("-", "")
    half = "R" in keys
    keys = keys.replace("R", "")
    move(x, y)
    time.sleep(0.25)
    for c in keys:
        if c.islower():
            key(KEYS[c], True)
    u.mouse_event(2, 0, 0, 0, 0)
    time.sleep(0.2)
    for c in keys:
        if c.isupper():
            key(KEYS[c.lower()], True)
    for i in range(1, n + 1):
        if half and i == n // 2:
            key(0x10, False)
        move(x + dx * i / n, y + dy * i / n)
        time.sleep(0.04)
    time.sleep(0.25)
    u.mouse_event(4, 0, 0, 0, 0)
    time.sleep(0.2)
    for c in keys:
        key(KEYS[c.lower()], False)
    time.sleep(0.2)


def listing():
    t = open(FILE, encoding="latin-1", newline="").read()
    out = {}
    for o in re.findall(r"<Object .*?</Object>", t, re.S):
        n = re.search(r'Name="([^"]*)"', o).group(1)
        pts = [tuple(round(float(v), 2) for v in p) for b in re.findall(r"<Points>(.*?)</Points>", o, re.S)
               for p in re.findall(r'x="([^"]*)" y="([^"]*)"', b)]
        f = re.search(r'<Font [^>]*?Height="([^"]*)"', o)
        out[n] = (pts, round(float(f.group(1)), 2) if f else None)
    return out


def save():
    before = os.stat(FILE).st_mtime_ns
    chord(0x11, 0x53)
    end = time.time() + 5
    while time.time() < end and os.stat(FILE).st_mtime_ns == before:
        time.sleep(0.1)
    time.sleep(0.4)
    return os.stat(FILE).st_mtime_ns != before


def differs(a, b):
    if a[1] != b[1] or len(a[0]) != len(b[0]):
        return True
    return any(abs(p[i] - q[i]) > 0.02 for p, q in zip(a[0], b[0]) for i in (0, 1))


def step(a):
    global P, OX, OY, S, base
    w = a[0]
    if w == "launch":
        if P:
            P.kill()
            P.wait()
            time.sleep(1)
        os.makedirs(B + "work", exist_ok=True)
        shutil.copyfile(B + "all.sbm", FILE)
        base = listing()
        P = subprocess.Popen([EXE, FILE])
        end = time.time() + 90
        m = None
        while time.time() < end and not m:
            time.sleep(0.5)
            m = next((h for h in tops() if cls(h) != "#32770" and "Scrapbook MAX!" in text(h)), None)
        time.sleep(6)
        log("windows", [(text(h), cls(h)) for h in tops()])
        key(0x12, True)
        key(0x12, False)
        u.ShowWindow(m, 3)
        u.SetForegroundWindow(m)
        time.sleep(2)
    elif w == "view":
        OX, OY, S = map(float, a[1:4])
    elif w == "sel":
        drag(float(a[1]), float(a[2]), 0, 0, n=1)
    elif w == "drag":
        drag(*map(float, a[1:5]), a[5] if len(a) > 5 else "-", int(a[6]) if len(a) > 6 else 12)
    elif w == "save":
        ok = save()
        now = listing()
        log("--", *a[1:], "" if ok else "(file not written)")
        for n, v in now.items():
            if n not in base or differs(v, base[n]):
                log("  ", n, *("%g,%g" % p for p in v[0]), "font", v[1])
    elif w == "undo":
        chord(0x11, 0x5A)
        save()
        bad = [n for n, v in listing().items() if n not in base or differs(v, base[n])]
        if bad:
            log("   UNDO LEFT", bad)
    elif w == "key":
        vk = int(a[1], 0)
        if len(a) > 2:
            chord({"ctrl": 0x11, "shift": 0x10}[a[2]], vk)
        else:
            key(vk, True)
            key(vk, False)
        time.sleep(0.3)
    elif w == "wheel":  # wheel N X Y: Ctrl + N wheel notches at a page point of the photo, then measure the zoom
        x, y = float(a[2]), float(a[3])
        px, py = round(OX + x * S), round(OY + y * S)
        x, y = (px - OX) / S, (py - OY) / S
        move(px, py)
        time.sleep(0.3)
        key(0x11, True)
        for _ in range(int(a[1])):
            u.mouse_event(0x800, 0, 0, 120, 0)
            time.sleep(0.6)
        key(0x11, False)
        time.sleep(0.5)
        step(["shot", "zoom" + a[1]])
        OX, OY, S = px - x, py - y, 1.0
        step(["sel", str(x), str(y)])
        step(["drag", str(x), str(y), "50", "0"])
        save()
        S = 50 / (listing()["Photo"][0][0][0] - base["Photo"][0][0][0])
        OX, OY = px - x * S, py - y * S
        log("zoom", S, "origin", OX, OY)
        step(["undo"])
    elif w == "gaps":  # gaps X Y: drag the photo so its left edge ends each side of the reach
        for g in (2, 3, 4, 5, -2, -3, -4, -5):
            dx = -int(300 * S - g)
            step(["sel", a[1], a[2]])
            step(["drag", a[1], a[2], str(dx), "0", "-", "40"])
            save()
            log("  left gap %.2f px ->" % (300 * S + dx), listing()["Photo"][0][0][0])
            step(["undo"])
    elif w in ("hold", "let"):
        key(int(a[1], 0), w == "hold")
        time.sleep(0.4)
    elif w == "shot":
        time.sleep(0.4)
        ImageGrab.grab(all_screens=True).save(OUT + a[1] + ".png")
    elif w == "sleep":
        time.sleep(float(a[1]))
    elif w == "quit":
        P.kill()
        P = None


try:
    for line in open(B + "job.txt", encoding="utf-8"):
        a = line.split("#")[0].split()
        if a:
            try:
                step(a)
            except Exception:
                log("ERR", line.strip(), traceback.format_exc())
finally:
    if P:
        P.kill()
    open(B + "done.txt", "w").write("done")
