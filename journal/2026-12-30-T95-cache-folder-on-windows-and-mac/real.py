"""T95: in the Windows VM's console session, drives the real openscrap. Watches C:\\t95\\job.txt, one step a line;
pictures and log.txt go to C:\\t95\\out, and done.txt says that a job is over. The user's folders are the real ones.

launch / kill / place (window to the top left, in front) / click X Y / key VK... / type TEXT / shot NAME / sleep S /
kept (log what is in the cache folder) / end
"""
import ctypes, os, subprocess, time, traceback
from ctypes import wintypes
from PIL import ImageGrab

u = ctypes.windll.user32
u.SetProcessDPIAware()
B = "C:\\t95\\"
CACHE = os.path.join(os.environ["LOCALAPPDATA"], "openscrap", "cache", "online-search")
ENUM = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
P = None
os.makedirs(B + "out", exist_ok=True)


def log(*a):
    with open(B + "out\\log.txt", "a", encoding="utf-8") as f:
        f.write(time.strftime("%H:%M:%S ") + " ".join(map(str, a)) + "\n")


def windows(title):
    found = []

    def one(h, _):
        t = ctypes.create_unicode_buffer(300)
        u.GetWindowTextW(h, t, 300)
        if u.IsWindowVisible(h) and title in t.value:
            found.append((h, t.value))
        return True

    u.EnumWindows(ENUM(one), 0)
    return found


def key(*vks):
    for vk in vks:
        u.keybd_event(vk, u.MapVirtualKeyW(vk, 0), 0, 0)
        time.sleep(0.05)
    for vk in reversed(vks):
        u.keybd_event(vk, u.MapVirtualKeyW(vk, 0), 2, 0)
        time.sleep(0.05)
    time.sleep(0.2)


def click(x, y):
    w, h = u.GetSystemMetrics(0), u.GetSystemMetrics(1)
    u.mouse_event(0x8001, int((x + 0.5) * 65536 / w), int((y + 0.5) * 65536 / h), 0, 0)
    time.sleep(0.3)
    u.mouse_event(2, 0, 0, 0, 0)
    time.sleep(0.1)
    u.mouse_event(4, 0, 0, 0, 0)
    time.sleep(0.6)


def step(line):
    global P
    word, _, rest = line.partition(" ")
    if word == "launch":
        said = open(B + "out\\app.txt", "a")
        P = subprocess.Popen([B + "openscrap.exe", "--editor"], stdout=said, stderr=subprocess.STDOUT)
    elif word == "kill":
        P.kill()
    elif word == "place":
        for h, title in windows("openscrap"):
            log("window", title)
            u.ShowWindow(h, 9)
            u.SetWindowPos(h, 0, 0, 0, 1200, 740, 0x40)
            key(0x12)
            u.SetForegroundWindow(h)
    elif word == "click":
        click(*map(int, rest.split()))
    elif word == "key":
        key(*(int(v, 0) for v in rest.split()))
    elif word == "type":
        for c in rest:
            key(u.VkKeyScanW(ord(c)) & 255)
    elif word == "shot":
        ImageGrab.grab(all_screens=True).save(B + "out\\" + rest + ".png")
    elif word == "sleep":
        time.sleep(float(rest))
    elif word == "kept":
        files = sorted(os.listdir(CACHE)) if os.path.isdir(CACHE) else None
        log("in", CACHE, "files:", None if files is None else len(files), "app exit:", P and P.poll())


end = time.time() + 3600
while time.time() < end:
    if not os.path.exists(B + "job.txt"):
        time.sleep(0.3)
        continue
    time.sleep(0.3)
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
