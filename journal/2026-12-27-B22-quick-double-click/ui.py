"""B22: times double-clicks on openscrap in the Windows VM's console session. Run it from C:\\b22 as a scheduled task.
Reads C:\\b22\\job.txt, one step a line; writes log.txt (its own steps and what openscrap prints, with one clock)
and done.txt.

Needs builds made with probe.patch beside it, such as before2.exe and after.exe.
- env WGPU_BACKEND dx12 gives Windows' software renderer (WARP), which shows the bug.
- env B22_NO_PAGES 1 switches the page renderer off, as in T39.
- Mesa's lavapipe is needed only for the vulkan default (see "Setup for later Windows checks" in
  research/adding-pictures.md).

env NAME VALUE / launch NAME [ARGS] / click X Y / dbl X Y MS / chord VK VK / key VK / shot NAME / sleep S / kill / end
X Y are from the corner of openscrap's window. dbl: a first click held 80 ms, then MS from its release to the second one's release, half of it held.
"""
import ctypes, os, subprocess, threading, time, traceback
from ctypes import wintypes
from PIL import ImageGrab

u = ctypes.windll.user32
u.SetProcessDPIAware()
B = "C:\\b22\\"
P = None
os.environ["WGPU_BACKEND"] = "vulkan"
LOG = open(B + "log.txt", "a", encoding="utf-8", buffering=1)


def log(*a):
    LOG.write(f"{time.perf_counter():.3f} " + " ".join(map(str, a)) + "\n")


def reader(pipe):
    for line in pipe:
        log("app:", line.rstrip())


def corner():
    r = wintypes.RECT()
    u.GetWindowRect(u.FindWindowW("Window Class", None), ctypes.byref(r))
    return r.left, r.top


def key(vk, down):
    u.keybd_event(vk, u.MapVirtualKeyW(vk, 0), 0 if down else 2, 0)
    time.sleep(0.05)


def move(x, y):
    w, h = u.GetSystemMetrics(0), u.GetSystemMetrics(1)
    u.mouse_event(0x8001, int((x + 0.5) * 65536 / w), int((y + 0.5) * 65536 / h), 0, 0)


def press(down):
    u.mouse_event(2 if down else 4, 0, 0, 0, 0)
    log("sent", "press" if down else "release")


def step(line):
    global P
    w, _, rest = line.partition(" ")
    a = rest.split()
    log("step", line)
    if w == "env":
        os.environ[a[0]] = a[1]
    elif w == "launch":
        P = subprocess.Popen([B + a[0]] + a[1:], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
                             encoding="utf-8", errors="replace", creationflags=0x08000000)
        threading.Thread(target=reader, args=(P.stdout,), daemon=True).start()
    elif w in ("click", "dbl"):
        left, top = corner()
        move(left + int(a[0]), top + int(a[1]))
        time.sleep(1)
        press(True)
        time.sleep(0.08)
        press(False)
        if w == "dbl":
            time.sleep(int(a[2]) / 2000)
            press(True)
            time.sleep(int(a[2]) / 2000)
            press(False)
        time.sleep(1.5)
    elif w == "chord":
        m, k = (int(v, 0) for v in a)
        key(m, True), key(k, True), key(k, False), key(m, False)
    elif w == "key":
        key(int(rest, 0), True), key(int(rest, 0), False)
    elif w == "shot":
        ImageGrab.grab().save(B + "out\\" + rest + ".png")
    elif w == "sleep":
        time.sleep(float(rest))
    elif w == "kill":
        P.kill()
    time.sleep(0.4)


os.makedirs(B + "out", exist_ok=True)
end = time.time() + 3 * 3600
while time.time() < end:
    time.sleep(0.2)
    if not os.path.exists(B + "job.txt"):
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
