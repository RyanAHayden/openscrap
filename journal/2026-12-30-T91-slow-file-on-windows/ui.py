"""T91: T42's driver, cut down, with a watch on how long openscrap's window takes to answer. Runs in the Windows VM's
console session. Reads C:\\t91\\job.txt once, one step a line; writes log.txt, and done.txt at the end.

launch FILE     start C:\\t91\\openscrap.exe --editor FILE, and the watch
place X Y W H   move openscrap's window there, and to the front
click X Y / key VK / chord VK VK / shot NAME / sleep S / wins / kill
freeze S        hold the whole program still for S seconds: the watch must then see a wait of S
longest NAME    log the window's longest wait since the last `longest` (or since launch), and start again

The watch sends the window an empty message (WM_NULL) again and again, 10 ms apart, and times each answer. An answer
that is still owed when `longest` comes counts too.
"""
import ctypes, os, subprocess, threading, time, traceback
from ctypes import wintypes
from PIL import ImageGrab

u = ctypes.windll.user32
u.SetProcessDPIAware()
u.SendMessageTimeoutW.argtypes = [wintypes.HWND, wintypes.UINT, ctypes.c_void_p, ctypes.c_void_p, wintypes.UINT,
                                  wintypes.UINT, ctypes.c_void_p]
B = "C:\\t91\\"
P = None
ENUM = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
start = time.monotonic()
worst, asked, answers = 0.0, None, 0


def log(*a):
    with open(B + "log.txt", "a", encoding="utf-8") as f:
        f.write(f"{time.monotonic() - start:7.2f} " + " ".join(map(str, a)) + "\n")


def wins():
    """openscrap's own windows, but not its console."""
    r = []

    def one(h, _):
        t, c, q, pid = (ctypes.create_unicode_buffer(300), ctypes.create_unicode_buffer(300), wintypes.RECT(),
                        wintypes.DWORD())
        u.GetWindowTextW(h, t, 300)
        u.GetClassNameW(h, c, 300)
        u.GetWindowRect(h, ctypes.byref(q))
        u.GetWindowThreadProcessId(h, ctypes.byref(pid))
        if P and pid.value == P.pid and u.IsWindowVisible(h) and t.value and "Console" not in c.value:
            r.append((h, t.value, q.left, q.top, q.right, q.bottom))
        return True

    u.EnumWindows(ENUM(one), 0)
    return r


def watch():
    global worst, asked, answers
    while P.poll() is None:
        found = wins()
        if not found:
            time.sleep(0.05)
            continue
        asked = time.monotonic()
        # 0: wait for the answer also when Windows thinks the window hangs. 30 s at most.
        u.SendMessageTimeoutW(found[0][0], 0, None, None, 0, 30000, None)
        worst, asked, answers = max(worst, time.monotonic() - asked), None, answers + 1
        time.sleep(0.01)


def key(vk, down):
    u.keybd_event(vk, u.MapVirtualKeyW(vk, 0), 0 if down else 2, 0)
    time.sleep(0.05)


def step(line):
    global P, worst, answers
    w, _, rest = line.partition(" ")
    a = rest.split()
    if w == "launch":
        P = subprocess.Popen([B + "openscrap.exe", "--editor", rest], stdout=open(B + "app.txt", "a"),
                             stderr=subprocess.STDOUT)
        threading.Thread(target=watch, daemon=True).start()
    elif w == "place":
        h = wins()[0][0]
        u.ShowWindow(h, 9)
        u.SetWindowPos(h, 0, *map(int, a), 0x40)
        key(0x12, True)
        u.SetForegroundWindow(h)
        key(0x12, False)
    elif w == "click":
        x, y = map(int, a)
        width, height = u.GetSystemMetrics(0), u.GetSystemMetrics(1)
        u.mouse_event(0x8001, int((x + 0.5) * 65536 / width), int((y + 0.5) * 65536 / height), 0, 0)
        time.sleep(0.2)
        u.mouse_event(2, 0, 0, 0, 0)
        time.sleep(0.08)
        u.mouse_event(4, 0, 0, 0, 0)
    elif w == "key":
        key(int(rest, 0), True)
        key(int(rest, 0), False)
    elif w == "chord":
        m, k = (int(v, 0) for v in a)
        key(m, True), key(k, True), key(k, False), key(m, False)
    elif w == "shot":
        ImageGrab.grab(all_screens=True).save(B + "out\\" + rest + ".png")
    elif w == "sleep":
        time.sleep(float(rest))
    elif w == "wins":
        log("wins", wins(), "exit", P.poll() if P else None)
    elif w == "longest":
        owed = asked
        log(rest, "longest wait", f"{max(worst, time.monotonic() - owed if owed else 0):.3f} s,", answers, "answers")
        worst, answers = 0.0, 0
    elif w == "freeze":
        process = ctypes.windll.kernel32.OpenProcess(0x0800, False, P.pid)
        ctypes.windll.ntdll.NtSuspendProcess(wintypes.HANDLE(process))
        time.sleep(float(rest))
        ctypes.windll.ntdll.NtResumeProcess(wintypes.HANDLE(process))
    elif w == "kill":
        P.kill()
        P.wait()


os.makedirs(B + "out", exist_ok=True)
for line in open(B + "job.txt", encoding="utf-8").read().splitlines():
    try:
        if line.split(" ")[0] in ("launch", "click", "key", "chord", "freeze", "shot", "kill"):
            log(line)
        step(line)
    except Exception:
        log("ERR", line, traceback.format_exc())
open(B + "done.txt", "w").write("done")
