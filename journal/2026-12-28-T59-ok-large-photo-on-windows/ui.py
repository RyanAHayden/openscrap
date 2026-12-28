"""T59: drives openscrap in the Windows VM's console session, and measures how long its window does not answer.
Watches C:\\t59\\job.txt, one step a line; writes log.txt and done.txt. After B20's and T48's driver.

launch FOLDER [FILE.sbm]    start C:\\t59\\FOLDER\\openscrap.exe --editor [FILE.sbm]
place X Y W H               move the app's window there, and to the front
click X Y / dbl X Y / key VK / shot NAME / sleep S / copy FILE FILE / only PHOTO (the one of ours in Pictures) / wins / kill / end
watch NAME S X Y [X2 Y2]    click X Y (and X2 Y2 0.9 s after it) and for S seconds from then ask the window for an answer (WM_NULL) without a
                            pause: logs every wait over 30 ms, as (seconds since the click, how long). A shot NAME-N.png
                            is taken every 0.5 s by a program of its own, so that it holds nothing up here.
idle NAME S                 the same without a click
"""
import ctypes, os, shutil, subprocess, sys, time, traceback
from ctypes import wintypes
from PIL import ImageGrab

B = "C:\\t59\\"
PICTURES = "C:\\Users\\runner\\Pictures\\"
u = ctypes.windll.user32
u.SetProcessDPIAware()
u.SendMessageTimeoutW.argtypes = [wintypes.HWND, wintypes.UINT, wintypes.WPARAM, wintypes.LPARAM, wintypes.UINT,
                                  wintypes.UINT, ctypes.POINTER(ctypes.c_size_t)]
P = None
ENUM = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)

if sys.argv[1:2] == ["shots"]:
    name, end = sys.argv[2], time.time() + float(sys.argv[3])
    n = 0
    while time.time() < end:
        ImageGrab.grab(all_screens=True).save(B + f"out\\{name}-{n}.png")
        n += 1
        time.sleep(0.5)
    sys.exit()


def log(*a):
    with open(B + "log.txt", "a", encoding="utf-8") as f:
        f.write(" ".join(map(str, a)) + "\n")


def wins():
    r = []

    def one(h, _):
        t, q, pid = ctypes.create_unicode_buffer(300), wintypes.RECT(), wintypes.DWORD()
        u.GetWindowTextW(h, t, 300)
        u.GetWindowRect(h, ctypes.byref(q))
        u.GetWindowThreadProcessId(h, ctypes.byref(pid))
        if u.IsWindowVisible(h) and t.value and P and pid.value == P.pid:
            r.append((h, t.value, q.left, q.top, q.right, q.bottom))
        return True

    u.EnumWindows(ENUM(one), 0)
    return r


def key(vk, down):
    u.keybd_event(vk, u.MapVirtualKeyW(vk, 0), 0 if down else 2, 0)
    time.sleep(0.05)


def move(x, y):
    w, h = u.GetSystemMetrics(0), u.GetSystemMetrics(1)
    u.mouse_event(0x8001, int((x + 0.5) * 65536 / w), int((y + 0.5) * 65536 / h), 0, 0)


def click(x, y, times=1, pause=0.3):
    move(x, y)
    time.sleep(pause)
    for _ in range(times):
        u.mouse_event(2, 0, 0, 0, 0)
        time.sleep(0.05)
        u.mouse_event(4, 0, 0, 0, 0)
        time.sleep(0.08)


def watch(name, seconds, at=()):
    h = wins()[0][0]
    subprocess.Popen([sys.executable, __file__, "shots", name, str(seconds)])
    time.sleep(1.5)
    for i in range(0, len(at), 2):
        click(at[i], at[i + 1], pause=0.9 if i else 0.1)
    start = time.perf_counter()
    waits, asked, answer = [], 0, ctypes.c_size_t()
    while (now := time.perf_counter()) < start + seconds:
        u.SendMessageTimeoutW(h, 0, 0, 0, 0, 20000, ctypes.byref(answer))
        took = time.perf_counter() - now
        asked += 1
        if took > 0.03:
            waits.append((round(now - start, 3), round(took * 1000)))
        time.sleep(0.001)
    longest = max((w[1] for w in waits), default=0)
    log(f"{name}: longest wait {longest} ms, {len(waits)} over 30 ms of {asked} asked;", *waits)


def step(line):
    global P
    w, *a = line.split()
    if w == "launch":
        P = subprocess.Popen([B + a[0] + "\\openscrap.exe", "--editor", *a[1:]], stdout=open(B + "app.txt", "a"),
                             stderr=subprocess.STDOUT)
    elif w == "place":
        h = wins()[0][0]
        u.ShowWindow(h, 9)
        u.SetWindowPos(h, 0, *map(int, a), 0x40)
        key(0x12, True)
        u.SetForegroundWindow(h)
        key(0x12, False)
    elif w in ("click", "dbl"):
        click(int(a[0]), int(a[1]), 2 if w == "dbl" else 1)
    elif w == "watch":
        watch(a[0], float(a[1]), [int(v) for v in a[2:]])
    elif w == "idle":
        watch(a[0], float(a[1]))
    elif w == "key":
        key(int(a[0], 0), True), key(int(a[0], 0), False)
    elif w == "shot":
        ImageGrab.grab(all_screens=True).save(B + "out\\" + a[0] + ".png")
    elif w == "sleep":
        time.sleep(float(a[0]))
    elif w == "wins":
        log("exit", P.poll() if P else None, *wins())
    elif w == "only":
        for name in ("small.jpg", "large.jpg", "huge.jpg"):
            if os.path.exists(PICTURES + name):
                os.remove(PICTURES + name)
        shutil.copy(B + a[0], PICTURES + a[0])
    elif w == "copy":
        os.makedirs(os.path.dirname(a[1]), exist_ok=True)
        shutil.copy(a[0], a[1])
    elif w == "kill":
        P.kill()
    time.sleep(0.4)


os.makedirs(B + "out", exist_ok=True)
end = time.time() + 2 * 3600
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
