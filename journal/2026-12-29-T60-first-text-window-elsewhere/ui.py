"""T60: drives openscrap in the Windows VM's console session, and measures how long its window does not answer
when Object > Caption is chosen. Watches C:\\t60\\job.txt, one step a line; writes log.txt and done.txt.
After T59's driver, but it asks from before the click, so a wait that begins at once is measured whole.

launch                      start C:\\t60\\openscrap.exe --editor
place X Y W H               move the app's window there, and to the front
click X Y / key VK / shot NAME / sleep S / wins / kill / end
watch NAME S X Y            click X Y, and for S seconds ask the window for an answer (WM_NULL) without a pause:
                            logs every wait over 20 ms, as (seconds since the mouse button went up, how long)
"""
import ctypes, os, subprocess, sys, threading, time, traceback
from ctypes import wintypes
from PIL import ImageGrab

B = "C:\\t60\\"
u = ctypes.windll.user32
u.SetProcessDPIAware()
u.SendMessageTimeoutW.argtypes = [wintypes.HWND, wintypes.UINT, wintypes.WPARAM, wintypes.LPARAM, wintypes.UINT,
                                  wintypes.UINT, ctypes.POINTER(ctypes.c_size_t)]
P = None
ENUM = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)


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


def click(x, y, up=None):
    move(x, y)
    time.sleep(0.6)
    u.mouse_event(2, 0, 0, 0, 0)
    time.sleep(0.3)
    if up is not None:
        up.append(time.perf_counter())
    u.mouse_event(4, 0, 0, 0, 0)


def watch(name, seconds, x, y):
    h = wins()[0][0]
    up, waits, answer = [], [], ctypes.c_size_t()
    clicker = threading.Thread(target=click, args=(x, y, up))
    end = time.perf_counter() + seconds
    clicker.start()
    while (now := time.perf_counter()) < end:
        u.SendMessageTimeoutW(h, 0, 0, 0, 0, 20000, ctypes.byref(answer))
        took = time.perf_counter() - now
        if took > 0.02:
            waits.append((now, took))
        time.sleep(0.001)
    clicker.join()
    after = [(round(at - up[0], 3), round(took * 1000)) for at, took in waits if at + took > up[0]]
    log(f"{name}: longest {max((w[1] for w in after), default=0)} ms, all {sum(w[1] for w in after)} ms;", *after)


def step(line):
    global P
    w, *a = line.split()
    if w == "launch":
        P = subprocess.Popen([B + "openscrap.exe", "--editor"], stdout=open(B + "app.txt", "a"), stderr=subprocess.STDOUT)
    elif w == "place":
        h = wins()[0][0]
        u.ShowWindow(h, 9)
        u.SetWindowPos(h, 0, *map(int, a), 0x40)
        key(0x12, True)
        u.SetForegroundWindow(h)
        key(0x12, False)
    elif w == "click":
        click(int(a[0]), int(a[1]))
    elif w == "watch":
        watch(a[0], float(a[1]), int(a[2]), int(a[3]))
    elif w == "key":
        key(int(a[0], 0), True), key(int(a[0], 0), False)
    elif w == "shot":
        ImageGrab.grab(all_screens=True).save(B + "out\\" + a[0] + ".png")
    elif w == "sleep":
        time.sleep(float(a[0]))
    elif w == "wins":
        log("exit", P.poll() if P else None, *wins())
    elif w == "kill":
        P.kill()
        P.wait()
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
